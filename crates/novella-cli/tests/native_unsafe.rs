//! 不安全调用契约经真实函数指针、动态派发和裸机目标产物验证。

#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::{
    path::Path,
    process::{Command, Output},
};

fn checked(command: &mut Command) -> Output {
    let output = command.output().expect("启动原生回归命令");
    assert!(
        output.status.success(),
        "{command:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn compile(source: &Path, output: &Path, options: &[&str]) {
    checked(
        Command::new(env!("CARGO_BIN_EXE_novella"))
            .arg("compile")
            .arg(source)
            .args(options)
            .arg("-o")
            .arg(output),
    );
}

#[test]
fn unsafe_callbacks_run_and_emit_bare_without_runtime_or_abi_changes() {
    let temporary = tempfile::tempdir().expect("创建不安全回调测试目录");
    let source = temporary.path().join("callbacks.nov");
    let program = r#"@no_alloc;
type Callback = unsafe func (int) -> int;
unsafe func increment(value: int) -> int { return value + 1; }
func double(value: int) -> int { return value * 2; }
func identity<T>(value: T) -> T { return value; }
func invoke(callback: Callback, value: int) -> int { unsafe { return callback(value); } }
func main() -> int {
    let dangerous: Callback = increment;
    let promoted: Callback = double;
    let cast = double as Callback;
    let inferred = identity(increment);
    if (invoke(dangerous, 4) != 5) { return 1; }
    if (invoke(promoted, 4) != 8) { return 2; }
    unsafe {
        if (cast(5) != 10) { return 3; }
        if (inferred(6) != 7) { return 4; }
    }
    return 0;
}
"#;
    std::fs::write(&source, program).expect("写入回调用例");
    for optimization in ["-O0", "-O2"] {
        let executable = temporary.path().join(format!("callbacks{optimization}"));
        compile(&source, &executable, &["--runtime", "none", optimization]);
        checked(&mut Command::new(&executable));
    }
    // 安全性是目标无关的前端规则；相同函数类型在裸机仍可构造 HIR 和对象。
    let bare_source = temporary.path().join("bare-callbacks.nov");
    std::fs::write(
        &bare_source,
        program.replace("@no_alloc;", "@no_alloc;\n@no_main;"),
    )
    .expect("写入裸机回调用例");
    let object = temporary.path().join("bare-callbacks.o");
    compile(
        &bare_source,
        &object,
        &["--target", "x86_64-unknown-none-elf", "--emit", "obj"],
    );
    let symbols = checked(Command::new("nm").arg("-u").arg(&object));
    assert!(
        symbols.stdout.is_empty(),
        "裸机不应引入运行时或宿主符号：{}",
        String::from_utf8_lossy(&symbols.stdout)
    );
    let hir = temporary.path().join("bare-callbacks.hir.json");
    compile(
        &bare_source,
        &hir,
        &["--target", "x86_64-unknown-none-elf", "--emit", "hir"],
    );
    let hir = std::fs::read_to_string(hir).expect("读取已定型 HIR");
    assert!(
        hir.contains("\"is_unsafe\": true"),
        "HIR 应保留函数类型安全标记"
    );
}

#[test]
fn unsafe_methods_and_dynamic_traits_run_with_managed_runtime() {
    let temporary = tempfile::tempdir().expect("创建方法安全回归目录");
    let source = temporary.path().join("methods.nov");
    std::fs::write(
        &source,
        r#"@no_std;
trait Read { unsafe func read(self) -> int; }
struct UnsafeReader(Read) {
    value: int;
    pub unsafe func read(self) -> int { return this.value; }
    pub static unsafe func staticRead(value: int) -> int { return value + 2; }
}
struct SafeReader(Read) {
    value: int;
    pub func read(self) -> int { return this.value; }
}
func genericRead<T: Read>(reader: T) -> int { unsafe { return reader.read(); } }
func main() -> int {
    let value = UnsafeReader{value: 17};
    let staticRead = UnsafeReader.staticRead;
    let erased: dyn Read = value;
    let safeErased: dyn Read = SafeReader{value: 19};
    unsafe {
        if (value.read() != 17) { return 1; }
        if (staticRead(20) != 22) { return 2; }
        if (erased.read() != 17) { return 3; }
        if (safeErased.read() != 19) { return 4; }
    }
    if (genericRead(value) != 17) { return 5; }
    return 0;
}
"#,
    )
    .expect("写入方法与动态派发用例");
    for optimization in ["-O0", "-O2"] {
        let executable = temporary.path().join(format!("methods{optimization}"));
        compile(
            &source,
            &executable,
            &["--runtime", "managed", optimization],
        );
        checked(&mut Command::new(&executable));
    }
}

#[test]
fn actual_std_unsafe_apis_reject_safe_calls_and_reexports() {
    let temporary = tempfile::tempdir().expect("创建标准库契约回归目录");
    for (name, import, helpers, body) in [
        (
            "copy",
            "pub from \"std:core/mem\" import copy;",
            "",
            "let src: u8[1] = [1]; let dst: u8[1] = [0]; copy(dst, src, 1);",
        ),
        (
            "all",
            "pub from \"std:core/algorithm\" import all;",
            "func positive(value: int) -> boolean { return value > 0; }",
            "let items: int[1] = [1]; all<int>(items, 1, positive);",
        ),
        (
            "unitAt",
            "pub from \"std:alloc/string\" import String;",
            "",
            "let text = String.fromInteger(1); text.unitAt(0);",
        ),
        (
            "writeUtf8",
            "pub from \"std:alloc/string\" import String;",
            "",
            "let text = String.fromInteger(1); let bytes: u8[1] = [0]; text.writeUtf8(bytes);",
        ),
    ] {
        let facade = temporary.path().join("facade.nov");
        std::fs::write(&facade, import).expect("写入标准库重导出门面");
        for reexported in [false, true] {
            let source = temporary.path().join(format!("{name}-{reexported}.nov"));
            let import = if reexported {
                format!(
                    "from \"facade\" import {};",
                    if matches!(name, "unitAt" | "writeUtf8") {
                        "String"
                    } else {
                        name
                    }
                )
            } else {
                import.strip_prefix("pub ").unwrap().to_owned()
            };
            std::fs::write(
                &source,
                format!("@no_std;\n{import}\n{helpers}\nfunc main() {{ {body} }}"),
            )
            .expect("写入标准库安全调用负例");
            let output = Command::new(env!("CARGO_BIN_EXE_novella"))
                .arg("check")
                .arg(&source)
                .output()
                .expect("检查标准库契约");
            let diagnostics = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(!output.status.success(), "{name} 的块外调用不应通过");
            assert!(
                diagnostics.contains("NVL3004"),
                "{name} 重导出={reexported} 应报稳定unsafe诊断：{diagnostics}"
            );
            assert!(
                !diagnostics.contains("NVL2001"),
                "负例不能依赖语法错误：{diagnostics}"
            );
        }
    }
}

#[test]
fn unsafe_string_protocol_and_main_cannot_run_implicitly() {
    let temporary = tempfile::tempdir().expect("创建隐式调用安全测试目录");
    let source = temporary.path().join("implicit.nov");
    for program in [
        "class Value { pub unsafe func __str(self) -> String { return String.fromInteger(1); } } func main() { let value = new Value(); let text = f\"{value}\"; }",
        "unsafe func main() {}",
    ] {
        std::fs::write(&source, program).expect("写入隐式调用负例");
        let output = Command::new(env!("CARGO_BIN_EXE_novella"))
            .arg("compile")
            .arg(&source)
            .args(["--emit", "obj", "-o"])
            .arg(temporary.path().join("implicit.o"))
            .output()
            .expect("检查隐式调用契约");
        let diagnostics = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            !output.status.success(),
            "不安全隐式调用不应通过：{program}"
        );
        assert!(
            diagnostics.contains("NVL3004"),
            "应报unsafe诊断：{diagnostics}"
        );
    }
}

#[test]
fn literal_storage_cannot_be_forged_or_exposed_by_safe_code() {
    let temporary = tempfile::tempdir().expect("创建字面量安全负例目录");
    for (name, body, diagnostic) in [
        ("pointer", "let pointer = \"abc\".asPointer();", "NVL3004"),
        ("unchecked", "let byte = \"abc\".unitAt(99);", "NVL3004"),
        ("field", "let text = \"abc\"; text.len = 99;", "NVL3002"),
        ("forge", "let text = CStr{data: null, len: 99};", "NVL3002"),
        ("implicit", "let text: String = \"abc\";", "NVL3002"),
        (
            "wide-pointer",
            "let pointer = toWide(\"abc\").unwrap().asPointer();",
            "NVL3004",
        ),
        (
            "wide-forge",
            "let text = WideString{storage: new Bytes()};",
            "NVL3002",
        ),
    ] {
        let source = temporary.path().join(format!("{name}.nov"));
        std::fs::write(
            &source,
            format!("from \"std:core/cstr\" import CStr;\nfrom \"std:alloc/utf16\" import WideString, toWide;\nfrom \"std:alloc/bytes\" import Bytes;\nfunc main() {{ {body} }}"),
        )
        .expect("写入字面量负例");
        let output = Command::new(env!("CARGO_BIN_EXE_novella"))
            .arg("check")
            .arg(source)
            .output()
            .expect("检查字面量负例");
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "安全代码不应通过：{name}");
        assert!(
            diagnostics.contains(diagnostic),
            "{name} 诊断错误：{diagnostics}"
        );
        assert!(
            !diagnostics.contains("NVL2001"),
            "负例不能依赖语法错误：{diagnostics}"
        );
    }
}
