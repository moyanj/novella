//! 浮点格式化经真实原生程序与 C 的最近偶数舍入 g 格式逐项对照。

#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::{
    collections::BTreeSet,
    fmt::Write,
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

fn double_cases() -> Vec<u64> {
    let mut cases = BTreeSet::new();
    // 每个指数均覆盖零尾数、最低位、中间位及最大尾数，并保留两种符号。
    for exponent in 0..=0x7ff_u64 {
        for fraction in [0, 1, 0x0008_0000_0000_0000, 0x000f_ffff_ffff_ffff] {
            let bits = (exponent << 52) | fraction;
            cases.extend([bits, bits | (1 << 63)]);
        }
    }
    // 十进制阶跃的两侧涵盖记法切换、指数位数变化及舍入进位。
    for exponent in -323..=308 {
        let bits = format!("1e{exponent}")
            .parse::<f64>()
            .expect("解析十进制双精度阶跃")
            .to_bits();
        for offset in -2..=2 {
            let neighbor = bits.checked_add_signed(offset).expect("正有限数的邻值");
            cases.extend([neighbor, neighbor | (1 << 63)]);
        }
    }
    // 这些二进制分数的第十八位恰为 5，分别命中偶数保持与奇数进位。
    for numerator in (1..64).step_by(2) {
        let bits = (1.0 + f64::from(numerator) / 131_072.0).to_bits();
        cases.extend([bits, bits | (1 << 63)]);
    }
    for value in [
        0.1_f64,
        1.25,
        std::f64::consts::PI,
        f64::MAX,
        f64::MIN_POSITIVE,
    ] {
        let bits = value.to_bits();
        cases.extend([bits, bits | (1 << 63)]);
    }
    let mut random = 0x243f_6a88_85a3_08d3_u64;
    for _ in 0..1_024 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        cases.insert(random);
    }
    cases.into_iter().collect()
}

fn single_cases() -> Vec<u32> {
    let mut cases = BTreeSet::new();
    for exponent in 0..=0xff_u32 {
        for fraction in [0, 1, 0x0040_0000, 0x007f_ffff] {
            let bits = (exponent << 23) | fraction;
            cases.extend([bits, bits | (1 << 31)]);
        }
    }
    for exponent in -45..=38 {
        let bits = format!("1e{exponent}")
            .parse::<f32>()
            .expect("解析十进制单精度阶跃")
            .to_bits();
        for offset in -2..=2 {
            if let Some(neighbor) = bits.checked_add_signed(offset) {
                cases.extend([neighbor, neighbor | (1 << 31)]);
            }
        }
    }
    // 第十位恰为 5，覆盖两种最近偶数舍入方向。
    for numerator in (1..64).step_by(2) {
        let bits = (1.0 + numerator as f32 / 512.0).to_bits();
        cases.extend([bits, bits | (1 << 31)]);
    }
    for value in [
        0.1_f32,
        1.25,
        std::f32::consts::PI,
        f32::MAX,
        f32::MIN_POSITIVE,
    ] {
        let bits = value.to_bits();
        cases.extend([bits, bits | (1 << 31)]);
    }
    let mut random = 0x9e37_79b9_u32;
    for _ in 0..1_024 {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        cases.insert(random);
    }
    cases.into_iter().collect()
}

fn reference_source(doubles: &[u64], singles: &[u32]) -> String {
    let mut source = String::from("#include <stdint.h>\n#include <stddef.h>\n");
    source.push_str("static const uint64_t double_bits[] = {\n");
    for bits in doubles {
        writeln!(source, "0x{bits:016x}ULL,").expect("写入双精度位模式");
    }
    source.push_str("};\nstatic const uint32_t single_bits[] = {\n");
    for bits in singles {
        writeln!(source, "0x{bits:08x}U,").expect("写入单精度位模式");
    }
    source.push_str(
        "};\n\
         double test_float64(size_t index) {\n\
             union { uint64_t bits; double number; } value = { .bits = double_bits[index] };\n\
             return value.number;\n\
         }\n\
         float test_float32(size_t index) {\n\
             union { uint32_t bits; float number; } value = { .bits = single_bits[index] };\n\
             return value.number;\n\
         }\n\
         #ifdef REFERENCE_MAIN\n\
         #include <stdio.h>\n\
         #include <fenv.h>\n\
         int main(void) {\n\
             if (fesetround(FE_TONEAREST) != 0) return 1;\n\
             for (size_t i = 0; i < sizeof double_bits / sizeof *double_bits; ++i)\n\
                 printf(\"%.17g\\n\", test_float64(i));\n\
             for (size_t i = 0; i < sizeof single_bits / sizeof *single_bits; ++i)\n\
                 printf(\"%.9g\\n\", (double)test_float32(i));\n\
             return 0;\n\
         }\n\
         #endif\n",
    );
    source
}

fn assert_same_lines(actual: &[u8], expected: &[u8], doubles: &[u64], singles: &[u32]) {
    let actual = std::str::from_utf8(actual).expect("原生程序输出 UTF-8");
    let expected = std::str::from_utf8(expected).expect("参考程序输出 UTF-8");
    let actual: Vec<_> = actual.lines().collect();
    let expected: Vec<_> = expected.lines().collect();
    assert_eq!(actual.len(), doubles.len() + singles.len());
    assert_eq!(actual.len(), expected.len());
    for (index, (actual, expected)) in actual.iter().zip(&expected).enumerate() {
        if index < doubles.len() {
            assert_eq!(actual, expected, "f64 位模式 {:#018x}", doubles[index]);
        } else {
            assert_eq!(
                actual,
                expected,
                "f32 位模式 {:#010x}",
                singles[index - doubles.len()]
            );
        }
    }
}

#[test]
fn general_float_format_matches_native_c_reference() {
    let doubles = double_cases();
    let singles = single_cases();
    let temporary = tempfile::tempdir().expect("创建浮点格式化原生回归目录");
    let reference_source_path = temporary.path().join("reference.c");
    std::fs::write(&reference_source_path, reference_source(&doubles, &singles))
        .expect("写入独立 C 参考与浮点位模式");
    let reference = temporary.path().join("reference");
    checked(
        Command::new("clang")
            .args(["-std=c11", "-O2", "-DREFERENCE_MAIN"])
            .arg(&reference_source_path)
            .args(["-lm", "-o"])
            .arg(&reference),
    );
    let expected = checked(Command::new(&reference).env("LC_ALL", "C")).stdout;
    let fixture = temporary.path().join("float-bits.o");
    checked(
        Command::new("clang")
            .args(["-std=c11", "-O2", "-c"])
            .arg(&reference_source_path)
            .arg("-o")
            .arg(&fixture),
    );
    let source = temporary.path().join("float-format.nov");
    std::fs::write(
        &source,
        format!(
            "extern func test_float64(index: usize) -> f64;\n\
             extern func test_float32(index: usize) -> f32;\n\
             func main() -> int {{\n\
                 let index: usize = 0;\n\
                 unsafe {{\n\
                     while (index < {}) {{\n\
                         let value = test_float64(index);\n\
                         println(String.fromFloat64(value));\n\
                         index += 1;\n\
                     }}\n\
                     index = 0;\n\
                     while (index < {}) {{\n\
                         let value = test_float32(index);\n\
                         println(f\"{{value}}\");\n\
                         index += 1;\n\
                     }}\n\
                 }}\n\
                 return 0;\n\
             }}\n",
            doubles.len(),
            singles.len()
        ),
    )
    .expect("写入 Novella 浮点原生用例");
    // 同一组原生对照在未优化与优化后各运行一次，检查位重解释和数组寻址。
    for optimization in ["-O0", "-O2"] {
        let executable = temporary.path().join(format!("float-format{optimization}"));
        checked(
            Command::new(env!("CARGO_BIN_EXE_novella"))
                .arg("compile")
                .arg(&source)
                .arg("--link-object")
                .arg(&fixture)
                .arg(optimization)
                .arg("-o")
                .arg(&executable),
        );
        let result = checked(Command::new(&executable).env("LC_ALL", "C"));
        assert_same_lines(&result.stdout, &expected, &doubles, &singles);
        let symbols = checked(Command::new("nm").arg("-u").arg(&executable));
        let symbols = String::from_utf8_lossy(&symbols.stdout);
        for removed in ["strfromd", "snprintf", "sprintf", "printf"] {
            assert!(
                !symbols.contains(removed),
                "仍依赖浮点格式化符号：{symbols}"
            );
        }
    }
}

#[test]
fn no_std_managed_float_format_needs_no_libc_formatting() {
    let temporary = tempfile::tempdir().expect("创建 no_std 浮点回归目录");
    let source = temporary.path().join("no-std-float.nov");
    std::fs::write(
        &source,
        "@no_std;\n\
         from \"std:alloc/string\" import String;\n\
         func main() -> int {\n\
             if (String.fromFloat64(0.1) != String.fromLiteral(\"0.10000000000000001\")) { return 1; }\n\
             if (String.fromFloat32(0.1) != String.fromLiteral(\"0.100000001\")) { return 2; }\n\
             if (String.fromFloat64(-0.0) != String.fromLiteral(\"-0\")) { return 3; }\n\
             if (String.fromFloat64(1e-5) != String.fromLiteral(\"1.0000000000000001e-05\")) { return 4; }\n\
             return 0;\n\
         }\n",
    )
    .expect("写入 no_std 浮点用例");
    let executable = temporary.path().join("no-std-float");
    checked(
        Command::new(env!("CARGO_BIN_EXE_novella"))
            .arg("compile")
            .arg(&source)
            .args(["--runtime", "managed", "-o"])
            .arg(&executable),
    );
    checked(&mut Command::new(&executable));
    let symbols = checked(Command::new("nm").arg("-u").arg(&executable));
    let symbols = String::from_utf8_lossy(&symbols.stdout);
    assert!(!symbols.contains("strfromd"), "{symbols}");
    assert!(!symbols.contains("printf"), "{symbols}");
}
