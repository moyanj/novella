//! 标准库内存、区间算法、重导出与短写处理的真实原生回归。

#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn compile(directory: &Path, name: &str, source: &str, options: &[&str]) -> PathBuf {
    let source_path = directory.join(format!("{name}.nov"));
    let output = directory.join(name);
    std::fs::write(&source_path, source).expect("写入标准库原生源码");
    let result = Command::new(env!("CARGO_BIN_EXE_novella"))
        .arg("compile")
        .arg(&source_path)
        .arg("-o")
        .arg(&output)
        .args(options)
        .output()
        .expect("启动标准库测试编译器");
    assert!(
        result.status.success(),
        "{name} 编译失败：\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    output
}

fn run(program: &Path) -> Output {
    let result = Command::new(program).output().expect("运行标准库原生产物");
    assert!(
        result.status.success(),
        "{} 退出异常：{:?}\n{}",
        program.display(),
        result.status.code(),
        String::from_utf8_lossy(&result.stderr)
    );
    result
}

const MEMORY_PROGRAM: &str = r#"
from "std:mem" import copy, move, fill, compare;

// 使用栈上连续字节字段，测试本身也不申请托管数组或依赖运行时。
struct Bytes {
    pub a: u8; pub b: u8; pub c: u8; pub d: u8;
    pub e: u8; pub f: u8; pub g: u8; pub h: u8;
}

func reset(bytes: u8*) {
    unsafe {
        let index: usize = 0;
        while (index < 8) {
            bytes[index] = (index * 37 + 128) as u8;
            index += 1;
        }
    }
}

func main() -> int {
    let data = Bytes{a: 0, b: 0, c: 0, d: 0, e: 0, f: 0, g: 0, h: 0};
    let saved = Bytes{a: 0, b: 0, c: 0, d: 0, e: 0, f: 0, g: 0, h: 0};
    let expected = Bytes{a: 0, b: 0, c: 0, d: 0, e: 0, f: 0, g: 0, h: 0};
    let bytes = &data.a;
    let original = &saved.a;
    let wanted = &expected.a;
    unsafe {
        copy(null, null, 0);
        move(null, null, 0);
        fill(null, 255, 0);
        if (compare(null, null, 0) != 0) { return 1; }
        let source: usize = 0;
        while (source < 8) {
            let destination: usize = 0;
            while (destination < 8) {
                let length: usize = 0;
                while (source + length <= 8 and destination + length <= 8) {
                    reset(bytes); reset(original); reset(wanted);
                    let index: usize = 0;
                    while (index < length) {
                        wanted[destination + index] = original[source + index];
                        index += 1;
                    }
                    move(&bytes[destination], &bytes[source], length);
                    if (compare(bytes, wanted, 8) != 0) { return 2; }
                    // copy 只测试不重叠区间与允许的自身复制。
                    if (source == destination or source + length <= destination or destination + length <= source) {
                        reset(bytes);
                        copy(&bytes[destination], &bytes[source], length);
                        if (compare(bytes, wanted, 8) != 0) { return 3; }
                    }
                    length += 1;
                }
                destination += 1;
            }
            let length: usize = 0;
            while (source + length <= 8) {
                reset(bytes); reset(wanted);
                let index: usize = 0;
                while (index < length) {
                    wanted[source + index] = 255;
                    index += 1;
                }
                fill(&bytes[source], 255, length);
                if (compare(bytes, wanted, 8) != 0) { return 4; }
                length += 1;
            }
            source += 1;
        }
        // 必须按无符号字节排序，且只由第一个不同位置决定结果。
        fill(bytes, 0, 8); fill(wanted, 0, 8);
        bytes[0] = 128; wanted[0] = 127;
        bytes[1] = 0; wanted[1] = 255;
        if (compare(bytes, wanted, 8) != 1) { return 5; }
        if (compare(wanted, bytes, 8) != -1) { return 6; }
        if (compare(bytes, bytes, 8) != 0) { return 7; }
        let mismatch: usize = 0;
        while (mismatch < 8) {
            reset(bytes); reset(wanted);
            bytes[mismatch] = 0; wanted[mismatch] = 255;
            if (compare(bytes, wanted, mismatch) != 0) { return 8; }
            if (compare(bytes, wanted, mismatch + 1) != -1) { return 9; }
            if (compare(wanted, bytes, 8) != 1) { return 10; }
            mismatch += 1;
        }
    }
    return 0;
}
"#;

#[test]
fn memory_ranges_without_runtime_at_o0_and_o2() {
    let temporary = tempfile::tempdir().expect("创建内存回归临时目录");
    for directive in ["no_alloc", "no_std"] {
        let source = format!("@{directive};\n{MEMORY_PROGRAM}");
        for optimization in ["0", "2"] {
            let name = format!("memory-{directive}-o{optimization}");
            let options = ["--runtime", "none", "-O", optimization];
            let executable = compile(temporary.path(), &name, &source, &options);
            assert!(run(&executable).stdout.is_empty());

            let object = compile(
                temporary.path(),
                &format!("{name}-object"),
                &source,
                &["--runtime", "none", "-O", optimization, "--emit", "obj"],
            );
            let symbols = Command::new("nm")
                .arg("-u")
                .arg(&object)
                .output()
                .expect("检查内存目标文件未定义符号");
            assert!(symbols.status.success());
            let undefined = String::from_utf8_lossy(&symbols.stdout);
            assert!(!undefined.contains("novella_rt_"), "{name}: {undefined}");
            let memory_helpers: Vec<&str> = undefined
                .split_whitespace()
                .filter(|symbol| matches!(*symbol, "memcpy" | "memmove" | "memset" | "memcmp"))
                .collect();
            if optimization == "0" {
                assert!(memory_helpers.is_empty(), "{name}: {undefined}");
            } else if !memory_helpers.is_empty() {
                // LLVM 可将优化后的字节循环识别成内存 helper；这不是标准库 extern。
                eprintln!("{name} 的 LLVM 优化引入内存 helper：{memory_helpers:?}");
            }
        }
    }
}

#[test]
fn core_memory_and_algorithms_emit_bare_objects_without_host_symbols() {
    let temporary = tempfile::tempdir().expect("创建裸机标准库临时目录");
    for (name, source) in [
        ("memory", format!("@no_alloc;\n{MEMORY_PROGRAM}")),
        ("algorithms", ALGORITHM_PROGRAM.to_owned()),
        ("integer-math", INTEGER_MATH_PROGRAM.to_owned()),
    ] {
        let object = compile(
            temporary.path(),
            &format!("bare-{name}"),
            &format!("@no_std;\n@no_main;\n{source}"),
            &[
                "--target",
                "x86_64-unknown-none-elf",
                "--runtime",
                "none",
                "--emit",
                "obj",
                "-O",
                "0",
            ],
        );
        let symbols = Command::new("nm")
            .arg("-u")
            .arg(&object)
            .output()
            .expect("检查裸机目标未定义符号");
        assert!(symbols.status.success());
        let undefined = String::from_utf8_lossy(&symbols.stdout);
        assert!(
            undefined.trim().is_empty(),
            "裸机 {name} 不应依赖宿主或托管运行时符号：{undefined}"
        );
        if name == "integer-math" {
            let symbols = Command::new("nm")
                .arg(&object)
                .output()
                .expect("检查裸机整数数学对象符号");
            assert!(symbols.status.success());
            let symbols = String::from_utf8_lossy(&symbols.stdout);
            for function in [
                "floatBits",
                "floatFromBits",
                "fabs",
                "trunc",
                "ceil",
                "floor",
                "round",
                "sqrt",
            ] {
                assert!(
                    !symbols.contains(function),
                    "裸机整数数学残留浮点函数 {function}：{symbols}"
                );
            }
        }
    }
}

const INTEGER_MATH_PROGRAM: &str = r#"
@no_alloc;
from "std:math" import abs, min, max;
func main() -> int {
    let low: i64 = -9223372036854775808;
    let high: i64 = 9223372036854775807;
    if (abs(low) != 0x8000000000000000) { return 1; }
    if (abs(high) != 0x7FFFFFFFFFFFFFFF) { return 2; }
    if (abs(-1) != 1 or abs(0) != 0 or abs(1) != 1) { return 3; }
    if (min(low, high) != low or min(high, low) != low) { return 4; }
    if (max(low, high) != high or max(high, low) != high) { return 5; }
    if (min(low, low) != low or max(high, high) != high) { return 6; }
    return 0;
}
"#;

#[test]
fn integer_math_runs_without_runtime_and_float_exports_follow_target_cfg() {
    let temporary = tempfile::tempdir().expect("创建整数数学条件编译临时目录");
    for optimization in ["0", "2"] {
        let executable = compile(
            temporary.path(),
            &format!("integer-math-o{optimization}"),
            INTEGER_MATH_PROGRAM,
            &["--runtime", "none", "-O", optimization],
        );
        assert!(run(&executable).stdout.is_empty());
    }
    // 检查公开接口被条件裁剪，而不是仅依赖后端删除未调用的函数。
    for item in ["PI", "E", "fabs", "trunc", "ceil", "floor", "round", "sqrt"] {
        let source = temporary.path().join(format!("bare-float-{item}.nov"));
        std::fs::write(
            &source,
            format!("@no_alloc;\n@no_main;\nfrom \"std:math\" import {item};\nfunc test() {{}}\n"),
        )
        .expect("写入裸机浮点接口反例");
        let result = Command::new(env!("CARGO_BIN_EXE_novella"))
            .arg("check")
            .arg(&source)
            .args(["--target", "x86_64-unknown-none-elf", "--runtime", "none"])
            .output()
            .expect("检查裸机浮点接口反例");
        assert!(!result.status.success(), "裸机不应导出 {item}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("NVL3001"),
            "{item} 应以稳定未导出诊断拒绝：{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

const ALGORITHM_PROGRAM: &str = r#"
@no_alloc;
from "std:algorithm" import all, any, findIndex, count, fold, forEach;

struct Visit { pub value: i32; pub trace: i32*; }

func record(pointer: Visit*) -> i32 {
    unsafe {
        let visit = *pointer;
        let trace = visit.trace;
        *trace = (*trace) * 10 + visit.value;
        return visit.value;
    }
}
func beforeThree(pointer: Visit*) -> boolean { return record(pointer) < 3; }
func equalsThree(pointer: Visit*) -> boolean { return record(pointer) == 3; }
func recordOnly(pointer: Visit*) { record(pointer); }
func append(total: i64, pointer: Visit*) -> i64 {
    return total * 10 + (record(pointer) as i64);
}
func positive(value: i32) -> boolean { return value > 0; }

// 同一源码也编译到无浮点裸机目标，只裁剪浮点实例。
@cfg(target_has_float)
func checkFloatInstance() -> boolean {
    let floats: f64[3] = [0.5, 1.5, 2.5];
    unsafe { return count(floats, 3, (value: f64) => value > 1.0) == 2; }
}
@cfg(not(target_has_float))
func checkFloatInstance() -> boolean { return true; }

func main() -> int {
    let trace: i32 = 0;
    let first = Visit{value: 1, trace: &trace};
    let second = Visit{value: 2, trace: &trace};
    let third = Visit{value: 3, trace: &trace};
    let fourth = Visit{value: 4, trace: &trace};
    let visits: Visit*[4] = [&first, &second, &third, &fourth];
    let empty: Visit*[0] = [];
    let values: i32[4] = [1, 2, 3, 4];
    let initial: i64 = 0;
    unsafe {
        if (all(visits, 4, beforeThree)) { return 1; }
        if (trace != 123) { return 2; }
        trace = 0;
        if (!any(visits, 4, equalsThree)) { return 3; }
        if (trace != 123) { return 4; }
        trace = 0;
        if (findIndex(visits, 4, equalsThree) != 2) { return 5; }
        if (trace != 123) { return 6; }
        trace = 0;
        if (count(visits, 4, equalsThree) != 1) { return 7; }
        if (trace != 1234) { return 8; }
        trace = 0;
        if (fold(visits, 4, initial, append) != 1234) { return 9; }
        if (trace != 1234) { return 10; }
        trace = 0;
        forEach(visits, 4, recordOnly);
        if (trace != 1234) { return 11; }
        trace = 0;
        if (!all(empty, 0, beforeThree)) { return 12; }
        if (any(empty, 0, equalsThree)) { return 13; }
        if (findIndex(empty, 0, equalsThree) != -1) { return 14; }
        if (count(empty, 0, equalsThree) != 0) { return 15; }
        if (fold(empty, 0, initial, append) != 0) { return 16; }
        forEach(empty, 0, recordOnly);
        if (trace != 0) { return 17; }
        if (!all(values, 4, positive)) { return 18; }
        if (!checkFloatInstance()) { return 19; }
        if (findIndex(values, 4, (value: i32) => value > 9) != -1) { return 20; }
        if (any(values, 4, (value: i32) => value < 0)) { return 21; }
        if (fold(values, 4, initial, (total: i64, value: i32) => total + (value as i64)) != 10) { return 22; }
        // 显式长度限制访问范围，不能把剩余数组元素也交给回调。
        if (count(values, 2, positive) != 2) { return 23; }
        if (findIndex(values, 2, (value: i32) => value == 3) != -1) { return 24; }
        trace = 0;
        forEach(visits, 2, (pointer: Visit*) => { record(pointer); });
        if (trace != 12) { return 25; }
    }
    return 0;
}
"#;

#[test]
fn generic_algorithms_preserve_types_order_and_short_circuiting() {
    let temporary = tempfile::tempdir().expect("创建泛型算法临时目录");
    for optimization in ["0", "2"] {
        let executable = compile(
            temporary.path(),
            &format!("algorithms-o{optimization}"),
            ALGORITHM_PROGRAM,
            &["--runtime", "none", "-O", optimization],
        );
        assert!(run(&executable).stdout.is_empty());
    }
}

#[test]
fn site_and_algorithms_survive_multiple_public_reexports() {
    let temporary = tempfile::tempdir().expect("创建重导出临时目录");
    std::fs::write(
        temporary.path().join("first.nov"),
        "pub from \"std:site\" import String, string, print, println;\npub from \"std:algorithm\" import all, fold;\n",
    )
    .expect("写入第一层重导出");
    std::fs::write(
        temporary.path().join("second.nov"),
        "pub from \"first\" import String, string, print, println, all, fold;\n",
    )
    .expect("写入第二层重导出");
    let source = r#"
from "second" import String as ForwardString, string as ForwardText, print as out, println as line, all as every, fold as reduce;
func main() -> int {
    let value: ForwardString = "链😀";
    let alias: ForwardText = value;
    let values: i32[3] = [1, 2, 3];
    let initial: i64 = 0;
    unsafe {
        if (!every(values, 3, (item: i32) => item > 0)) { return 1; }
        if (reduce(values, 3, initial, (sum: i64, item: i32) => sum + (item as i64)) != 6) { return 2; }
    }
    out(""); out(alias); line(ForwardString.fromInteger(42));
    return 0;
}
"#;
    let executable = compile(temporary.path(), "reexports", source, &[]);
    assert_eq!(run(&executable).stdout, "链😀42\n".as_bytes());
}

#[test]
fn bare_managed_strings_omit_host_io_and_float_formatting() {
    let temporary = tempfile::tempdir().expect("创建裸机托管字符串临时目录");
    let source = r#"
@no_std;
@no_main;
from "std:string" import String;
func main() -> usize {
    let empty = new String();
    let message = empty + "裸机😀" + String.fromInteger(42);
    let storage: u64[4] = [0, 0, 0, 0];
    unsafe { return message.writeUtf8(&storage[0] as u8*); }
}
"#;
    let object = compile(
        temporary.path(),
        "bare-managed-string",
        source,
        &[
            "--target",
            "x86_64-unknown-none-elf",
            "--runtime",
            "managed",
            "--emit",
            "obj",
            "-O",
            "0",
        ],
    );
    let symbols = Command::new("nm")
        .arg(&object)
        .output()
        .expect("检查裸机字符串对象符号");
    assert!(symbols.status.success());
    let symbols = String::from_utf8_lossy(&symbols.stdout);
    assert!(symbols.contains("writeUtf8"), "{symbols}");
    assert!(symbols.contains("novella_rt_"), "{symbols}");
    for method in [
        "fromFloat32",
        "fromFloat64",
        "formatFloat",
        "floatMultiply",
        "floatDigit",
    ] {
        assert!(
            !symbols.contains(method),
            "无浮点目标残留 {method}：{symbols}"
        );
    }
    for line in symbols.lines() {
        let mut fields = line.split_whitespace();
        if fields.next() != Some("U") {
            continue;
        }
        let symbol = fields.next().expect("未定义符号名称");
        assert!(
            !matches!(
                symbol,
                "write"
                    | "printf"
                    | "fprintf"
                    | "sprintf"
                    | "snprintf"
                    | "vsnprintf"
                    | "vsprintf"
                    | "puts"
                    | "putchar"
            ),
            "裸机字符串不应引用宿主输出或格式化：{symbol}"
        );
    }

    // cfg 裁剪还须作用于公开接口，不能只靠未使用 extern 不进入对象文件。
    let rejected = temporary.path().join("bare-host-write.nov");
    std::fs::write(
        &rejected,
        "@no_std;\n@no_main;\nfrom \"std:ffi\" import write;\nfunc main() {}\n",
    )
    .expect("写入裸机宿主接口反例");
    let result = Command::new(env!("CARGO_BIN_EXE_novella"))
        .arg("check")
        .arg(&rejected)
        .args([
            "--target",
            "x86_64-unknown-none-elf",
            "--runtime",
            "managed",
        ])
        .output()
        .expect("检查裸机宿主接口反例");
    assert!(!result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stderr).contains("NVL3001"),
        "应以稳定未导出诊断拒绝裸机 write：{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn stdout_retries_short_writes_and_handles_empty_and_unicode() {
    let temporary = tempfile::tempdir().expect("创建短写回归临时目录");
    let shim = temporary.path().join("short-write.c");
    let object = temporary.path().join("short-write.o");
    std::fs::write(
        &shim,
        r#"
#include <stddef.h>
#include <sys/syscall.h>
#include <sys/types.h>
#include <unistd.h>

static int calls = 0;
int recordedWrites(void) { return calls; }
ssize_t write(int fd, const void *bytes, size_t length) {
    ++calls;
    if (length == 0) { return 0; }
    return syscall(SYS_write, fd, bytes, (size_t)1);
}
"#,
    )
    .expect("写入短写注入对象源码");
    let compilation = Command::new("clang")
        .arg("-c")
        .arg(&shim)
        .arg("-o")
        .arg(&object)
        .output()
        .expect("编译短写注入对象");
    assert!(
        compilation.status.success(),
        "{}",
        String::from_utf8_lossy(&compilation.stderr)
    );
    let expected = "\n甲😀乙\n";
    let source = format!(
        r#"
extern func recordedWrites() -> i32;
func main() -> int {{
    print("");
    unsafe {{ if (recordedWrites() != 0) {{ return 1; }} }}
    println(""); print("甲😀"); println("乙");
    unsafe {{ if (recordedWrites() != {}) {{ return 2; }} }}
    return 0;
}}
"#,
        expected.len()
    );
    let executable = compile(
        temporary.path(),
        "short-write",
        &source,
        &["--link-object", object.to_str().expect("短写对象路径")],
    );
    assert_eq!(run(&executable).stdout, expected.as_bytes());
}
