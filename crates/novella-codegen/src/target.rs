//! 裸机目标约束与最终目标文件的依赖审计。

use std::collections::HashSet;

use inkwell::values::BasicValue;
use inkwell::{
    attributes::{Attribute, AttributeLoc},
    context::Context,
    memory_buffer::MemoryBuffer,
    module::Module,
};
use novella_core::target::RuntimeMode;
use novella_hir::{HirProgram, HirType};
use object::{Object, ObjectSection, ObjectSymbol};

pub(crate) fn validate_type(ty: &HirType) -> Result<()> {
    match ty {
        HirType::Float(_) => Err(CodegenError("裸机目标不支持显式浮点类型".into())),
        HirType::Pointer(inner) | HirType::Array(inner, _) => validate_type(inner),
        HirType::Tuple(elements) => elements.iter().try_for_each(validate_type),
        HirType::Function(signature) => {
            validate_type(&signature.ret)?;
            signature.params.iter().try_for_each(validate_type)
        }
        _ => Ok(()),
    }
}

use crate::{CodegenError, Result};

/// 裸机目标的函数属性；`features` 取自目标描述（禁用向量寄存器，避免整数聚合
/// 复制被选择为 SIMD 指令），与目标机器创建时传入的特性串保持一致。
pub(crate) fn attributes(context: &Context, module: &Module<'_>, features: &str) {
    // 统一在全部辅助函数生成后应用，避免自动析构和数组包装遗漏约束。
    for function in module.get_functions() {
        for name in ["noredzone", "noimplicitfloat", "nounwind"] {
            function.add_attribute(
                AttributeLoc::Function,
                context.create_enum_attribute(Attribute::get_named_enum_kind_id(name), 0),
            );
        }
        function.add_attribute(
            AttributeLoc::Function,
            context.create_string_attribute("target-features", features),
        );
        function.add_attribute(
            AttributeLoc::Function,
            context.create_string_attribute("frame-pointer", "all"),
        );
    }
}

pub(crate) fn audit(
    program: &HirProgram,
    module: &Module<'_>,
    buffer: &MemoryBuffer<'_>,
    user_externs: &HashSet<String>,
) -> Result<bool> {
    let mut managed = program.requirements.managed;
    // HIR 的需求之外，后端实际引入的 runtime 调用也必须纳入链接契约。
    for function in module.get_functions() {
        let name = function.get_name().to_string_lossy();
        if name.starts_with("novella_rt_")
            && function
                .as_global_value()
                .as_pointer_value()
                .get_first_use()
                .is_some()
        {
            managed = true;
        }
    }
    // object 统一解析 ELF/COFF/Mach-O，避免 LLVM C 迭代器把 Mach-O 的重定位
    // 索引误作普通符号索引；只审计重定位实际引用的未定义符号。
    let binary =
        object::File::parse(buffer.as_slice()).map_err(|error| CodegenError(error.to_string()))?;
    for source_section in binary.sections() {
        for (_, relocation) in source_section.relocations() {
            let object::RelocationTarget::Symbol(index) = relocation.target() else {
                continue;
            };
            let symbol = binary
                .symbol_by_index(index)
                .map_err(|error| CodegenError(error.to_string()))?;
            if !symbol.is_undefined() {
                continue;
            }
            let name = symbol
                .name()
                .map_err(|error| CodegenError(error.to_string()))?;
            let name = if program.spec.os == "macos" {
                name.strip_prefix('_').unwrap_or(name)
            } else {
                name
            };
            if name.is_empty() {
                continue;
            }
            if name.starts_with("novella_rt_") {
                managed = true;
            } else if program.target.is_bare_metal()
                && !user_externs.contains(name)
                && !matches!(name, "memcpy" | "memmove" | "memset" | "memcmp")
            {
                // 按来源区分用户 extern 与 LLVM 隐式 helper；不能按 __ 前缀误伤用户符号。
                return Err(CodegenError(format!(
                    "裸机目标不支持编译器引入的外部 helper `{name}`"
                )));
            }
            if program.spec.is_like_bare
                && (name.starts_with("_Unwind_")
                    || name.starts_with("__cxa_")
                    || matches!(
                        name,
                        "__gxx_personality_v0"
                            | "__gxx_personality_seh0"
                            | "__gcc_personality_v0"
                            | "rust_eh_personality"
                    ))
            {
                return Err(CodegenError(format!("裸机目标不支持异常辅助依赖 `{name}`")));
            }
        }
    }
    if program.target.runtime == RuntimeMode::None && managed {
        return Err(CodegenError(
            "runtime=none 的目标文件仍包含 novella_rt 依赖".into(),
        ));
    }
    Ok(managed)
}
