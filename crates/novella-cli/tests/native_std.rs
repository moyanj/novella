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

#[test]
fn utf16_boundaries_and_windows_command_line_rules_run_natively() {
    let temporary = tempfile::tempdir().expect("创建宽字符边界测试目录");
    let source = r#"
from "std:alloc/utf16" import toWide, toWideUnits, fromWide;
from "std:sys/windows/args" import parseCommandLine;
from "std:io/error" import isDnsError;
func main() -> int {
    let wide = toWide("甲😀z").unwrap();
    if (wide.length() != 4) { return 1; }
    unsafe {
        if (!fromWide(wide.asPointer(), wide.length()).unwrap().toString().unwrap().equals(String.fromLiteral("甲😀z"))) { return 2; }
        let high: u16[1] = [55296];
        let low: u16[1] = [56320];
        let wrong: u16[2] = [55296, 65];
        if (fromWide(&high[0], 1).unwrapErr() != 84) { return 3; }
        if (fromWide(&low[0], 1).unwrapErr() != 84) { return 4; }
        if (fromWide(&wrong[0], 2).unwrapErr() != 84) { return 5; }
        if (!fromWide(null, 0).unwrap().isEmpty()) { return 6; }
    }
    if (toWide("a\0b").unwrapErr() != 22 or toWide("").unwrap().length() != 0) { return 7; }
    let explicitLength = toWideUnits("a\0😀").unwrap();
    unsafe {
        if (!fromWide(explicitLength.asPointer(), explicitLength.length()).unwrap().toString().unwrap().equals(String.fromLiteral("a\0😀"))) { return 18; }
    }
    if (!isDnsError(65537) or isDnsError(131073) or isDnsError(262200)) { return 19; }
    let arguments = parseCommandLine("\"C:\\程序 名\\app.exe\" \"\" \"中文😀\" a\\\"b \"a\"\"b\" tail\\\\");
    if (arguments.length() != 6) { return 8; }
    if (!arguments.get(0).unwrap().toString().unwrap().equals(String.fromLiteral("C:\\程序 名\\app.exe"))) { return 9; }
    if (!arguments.get(1).unwrap().isEmpty()) { return 10; }
    if (!arguments.get(2).unwrap().toString().unwrap().equals(String.fromLiteral("中文😀"))) { return 11; }
    if (!arguments.get(3).unwrap().toString().unwrap().equals(String.fromLiteral("a\"b"))) { return 12; }
    if (!arguments.get(4).unwrap().toString().unwrap().equals(String.fromLiteral("a\"b"))) { return 13; }
    if (!arguments.get(5).unwrap().toString().unwrap().equals(String.fromLiteral("tail\\\\"))) { return 14; }
    let special = parseCommandLine("\"a b\".exe a\\\\\"b c\"");
    if (special.length() != 2) { return 15; }
    if (!special.get(0).unwrap().toString().unwrap().equals(String.fromLiteral("a b.exe"))) { return 16; }
    if (!special.get(1).unwrap().toString().unwrap().equals(String.fromLiteral("a\\b c"))) { return 17; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        run(&compile(
            temporary.path(),
            "wide-boundaries",
            source,
            &[optimization],
        ));
    }
}

#[test]
fn pointer_offsets_and_generic_layout_run_without_runtime() {
    let temporary = tempfile::tempdir().expect("创建指针布局测试目录");
    let program = r#"@no_alloc;
from "std:core/mem" import sizeOf;
struct Padded { pub byte: u8; pub word: u64; }
func main() -> int {
    if (sizeOf<u8>() != 1 or sizeOf<u64>() != 8) { return 1; }
    if (sizeOf<Padded>() != 16) { return 2; }
    let values: u64[4] = [11, 22, 33, 44];
    unsafe {
        let start = &values[0];
        let end = start + 3;
        if (*end != 44 or *(end - 2) != 22) { return 3; }
        if (end - start != 3 or start - end != -3) { return 4; }
        if (*(end + -1) != 33 or *(2 + start) != 33) { return 5; }
        if ((end as u8*) - (start as u8*) != 24) { return 6; }
        let unsigned: u8 = 255;
        let signed: i8 = -1;
        let space: u64[256];
        let base = &space as u64*;
        if ((base + unsigned) - base != 255) { return 7; }
        if (*(end + signed) != 33) { return 8; }
    }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let output = compile(
            temporary.path(),
            &format!("layout{optimization}"),
            program,
            &["--runtime", "none", optimization],
        );
        run(&output);
    }
}

#[test]
fn utf8_literals_are_safe_static_values_and_preserve_nul() {
    let temporary = tempfile::tempdir().expect("创建安全字面量测试目录");
    let program = r#"@no_alloc;
const TEXT = "甲😀\0乙";
func main() -> int {
    if (TEXT.length() != 11 or TEXT.byteLength() != 11) { return 1; }
    let (found, first) = TEXT.get(0);
    if (!found or first != 231) { return 2; }
    let (outside, ignored) = TEXT.get(11);
    if (outside) { return 3; }
    let (overflow, unused) = TEXT.get((-1 as isize) as usize);
    if (overflow) { return 4; }
    if (!TEXT.equals("甲😀\0乙") or !"".isEmpty()) { return 5; }
    if (!r"甲😀".equals("甲😀")) { return 6; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let output = compile(
            temporary.path(),
            &format!("literal{optimization}"),
            program,
            &["--runtime", "none", optimization],
        );
        run(&output);
    }
    let bare = compile(
        temporary.path(),
        "bare-literal",
        &program.replace("@no_alloc;", "@no_alloc;\n@no_main;"),
        &["--target", "x86_64-unknown-none-elf", "--emit", "obj"],
    );
    let symbols = Command::new("nm")
        .arg("-u")
        .arg(bare)
        .output()
        .expect("检查裸机字面量符号");
    assert!(symbols.status.success());
    assert!(symbols.stdout.is_empty(), "字面量不应依赖分配器或宿主符号");
}

#[test]
fn utf8_validation_and_c_interop_preserve_string_invariants() {
    let temporary = tempfile::tempdir().expect("创建 UTF-8 测试目录");
    let program = r#"
from "std:core/utf8" import isValid;
class CStr {
    pub value: int;
    pub func __init(self, value: int) { this.value = value; }
    pub func __str(self) -> String { return String.fromInteger(this.value); }
}
func main() -> int {
    let literal = "甲😀\0乙";
    let text = String.fromLiteral(literal);
    if (text.length() != 11 or text.charCount() != 4) { return 1; }
    if (text.isCharBoundary(1) or !text.isCharBoundary(3)) { return 2; }
    if (!text.slice(3, 4).equals(String.fromLiteral("😀"))) { return 3; }
    unsafe {
        let pointer = literal.asPointer();
        if (pointer[11] != 0) { return 4; }
        let (valid, copied) = String.fromUtf8(pointer, literal.length());
        if (!valid or !copied.equals(text)) { return 5; }
        let (cValid, cText) = String.fromCString(pointer);
        if (!cValid or cText.length() != 7) { return 6; }
        let overlong: u8[2] = [0xC0, 0x80];
        let surrogate: u8[3] = [0xED, 0xA0, 0x80];
        let tooLarge: u8[4] = [0xF4, 0x90, 0x80, 0x80];
        if (isValid(overlong, 2) or isValid(surrogate, 3) or isValid(tooLarge, 4)) { return 7; }
        if (isValid(pointer, 4) or !isValid(null, 0)) { return 8; }
        let (invalid, rejected) = String.fromUtf8(surrogate, 3);
        if (invalid or rejected != null) { return 9; }
    }
    println(literal);
    println(f"值={literal}");
    let custom = new CStr(7);
    if (!f"{custom}".equals(String.fromLiteral("7"))) { return 10; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let output = compile(
            temporary.path(),
            &format!("utf8{optimization}"),
            program,
            &[optimization],
        );
        assert_eq!(run(&output).stdout, "甲😀\0乙\n值=甲😀\0乙\n".as_bytes());
    }
}

#[test]
fn optional_results_and_vectors_preserve_values_and_ownership() {
    let temporary = tempfile::tempdir().expect("创建泛型容器测试目录");
    let program = r#"
from "std:alloc/option" import Option, some, none;
from "std:alloc/result" import Result, ok, err;
from "std:collections/vector" import Vector;
class Counter { pub destroyed: int; pub func __init(self) { this.destroyed = 0; } }
class Tracked {
    pub value: int;
    pub counter: Counter;
    pub func __init(self, value: int, counter: Counter) { this.value = value; this.counter = counter; }
    pub func __destroy(self) { this.counter.destroyed += 1; }
}
func twice(value: int) -> int { return value * 2; }
func positive(value: int) -> boolean { return value > 0; }
func fallback() -> int { return 19; }
func checked(value: int) -> Result<int, int> {
    if (value < 0) { return err<int, int>(value); }
    return ok<int, int>(value * 2);
}
func manage(counter: Counter) {
    let values = new Vector<Tracked>();
    let index: int = 0;
    while (index < 40) { values.push(new Tracked(index, counter)); index += 1; }
    let saved = values.get(7);
    values.clear();
    if (saved.unwrap().value != 7) { unsafe { fail(); } }
}
extern func abort();
unsafe func fail() { unsafe { abort(); } }
func main() -> int {
    let empty = none<int>();
    if (!empty.isNone() or empty.unwrapOr(8) != 8 or empty.unwrapOrElse(fallback) != 19) { return 1; }
    if (some<int>(3).map<int>(twice).unwrap() != 6) { return 2; }
    if (!some<int>(-1).filter(positive).isNone()) { return 3; }
    let nullValue: Tracked = null;
    if (!some<Tracked>(nullValue).isSome()) { return 4; }
    if (checked(3).map<int>(twice).unwrap() != 12) { return 5; }
    if (checked(-7).mapErr<int>(twice).unwrapErr() != -14) { return 6; }
    if (checked(2).andThen<int>(checked).unwrap() != 8) { return 7; }
    let values = new Vector<int>();
    let index: int = 0;
    while (index < 40) { values.push(index); index += 1; }
    if (values.length() != 40 or values.capacity() < 40) { return 8; }
    if (!values.insert(1, 99) or values.get(1).unwrap() != 99) { return 9; }
    if (values.remove(1).unwrap() != 99 or values.get(1).unwrap() != 1) { return 10; }
    if (!values.set(0, 88) or values.set(90, 1)) { return 11; }
    if (values.pop().unwrap() != 39 or !values.get(39).isNone()) { return 12; }
    values.reverse();
    if (values.get(0).unwrap() != 38) { return 13; }
    let copied = values.clone();
    copied.extend(copied);
    if (copied.length() != 78 or values.length() != 39) { return 14; }
    values.clear();
    if (!values.pop().isNone() or !values.isEmpty()) { return 15; }
    let counter = new Counter();
    manage(counter);
    if (counter.destroyed != 40) { return 16; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let output = compile(
            temporary.path(),
            &format!("containers{optimization}"),
            program,
            &[optimization],
        );
        run(&output);
    }
}

#[test]
fn hash_collections_deques_and_heaps_handle_collisions_and_reordering() {
    let temporary = tempfile::tempdir().expect("创建集合测试目录");
    let program = r#"
from "std:collections/map" import Map;
from "std:collections/set" import Set;
from "std:collections/deque" import Deque;
from "std:collections/heap" import Heap;
from "std:core/hash" import integer, text;
func collide(value: int) -> u64 { return 1; }
func equal(left: int, right: int) -> boolean { return left == right; }
func compare(left: int, right: int) -> int {
    if (left < right) { return -1; }
    if (left > right) { return 1; }
    return 0;
}
func main() -> int {
    let map = new Map<int, int>(collide, equal);
    let index: int = 0;
    while (index < 100) { map.insert(index, index * 3); index += 1; }
    if (map.length() != 100 or map.keys().length() != 100 or map.values().length() != 100) { return 1; }
    index = 0;
    while (index < 100) {
        if (map.get(index).unwrap() != index * 3) { return 2; }
        index += 1;
    }
    if (map.insert(50, 999).unwrap() != 150 or map.length() != 100) { return 3; }
    if (map.remove(50).unwrap() != 999 or map.containsKey(50) or !map.remove(150).isNone()) { return 4; }
    map.clear();
    if (!map.isEmpty() or !map.get(1).isNone()) { return 5; }
    let set = new Set<int>(collide, equal);
    if (!set.insert(1) or set.insert(1) or !set.contains(1)) { return 6; }
    if (!set.remove(1) or set.remove(1) or !set.isEmpty()) { return 7; }
    let queue = new Deque<int>();
    index = 0;
    while (index < 100) { queue.pushBack(index); index += 1; }
    index = 0;
    while (index < 70) { if (queue.popFront().unwrap() != index) { return 8; } index += 1; }
    index = 100;
    while (index < 200) { queue.pushBack(index); index += 1; }
    queue.pushFront(69);
    if (queue.popFront().unwrap() != 69 or queue.popBack().unwrap() != 199) { return 9; }
    index = 70;
    while (!queue.isEmpty()) { if (queue.popFront().unwrap() != index) { return 10; } index += 1; }
    if (index != 199 or !queue.popBack().isNone()) { return 11; }
    let heap = new Heap<int>(compare);
    index = 100;
    while (index > 0) { index -= 1; heap.push((index * 37) % 100); }
    if (heap.peek().unwrap() != 0) { return 12; }
    index = 0;
    while (index < 100) { if (heap.pop().unwrap() != index) { return 13; } index += 1; }
    if (!heap.pop().isNone()) { return 14; }
    if (text("hello") != 0xA430D84680AABD0B or integer(0) != 0) { return 15; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let output = compile(
            temporary.path(),
            &format!("collections{optimization}"),
            program,
            &[optimization],
        );
        run(&output);
    }
}

#[test]
fn bytes_text_search_and_output_protocol_keep_checked_boundaries() {
    let temporary = tempfile::tempdir().expect("创建字节与文本测试目录");
    let program = r#"
from "std:alloc/bytes" import Bytes;
from "std:core/cstr" import Text;
class Changing(Text) {
    pub calls: usize;
    pub func __init(self) { this.calls = 0; }
    pub func length(self) -> usize { this.calls += 1; return this.calls; }
    pub unsafe func unitAt(self, index: usize) -> u8 { return 120; }
}
func main() -> int {
    let text = String.fromLiteral("甲😀乙");
    if (!text.startsWith("甲") or !text.endsWith("乙") or !text.contains("😀")) { return 1; }
    if (text.find("😀") != 3 or text.find("不存在") != -1 or text.find("") != 0) { return 2; }
    if (!String.fromLiteral(" \t甲😀\n").trimAscii().equals(String.fromLiteral("甲😀"))) { return 3; }
    let parts = String.fromLiteral("甲,,乙,").split(String.fromLiteral(","));
    if (parts.length() != 4 or !parts.get(1).unwrap().isEmpty() or !parts.get(3).unwrap().isEmpty()) { return 4; }
    let bytes = Bytes.fromText("甲😀\0乙");
    if (bytes.length() != 11 or bytes.toString().unwrap().charCount() != 4) { return 5; }
    let saved = bytes.clone();
    bytes.extend(bytes);
    if (bytes.length() != 22 or saved.length() != 11) { return 6; }
    bytes.truncate(3);
    if (!bytes.toString().unwrap().equals(String.fromLiteral("甲"))) { return 7; }
    bytes.set(0, 0xFF);
    if (bytes.toString().unwrapErr() != 0 or !bytes.get(3).isNone()) { return 8; }
    bytes.clear();
    if (!bytes.pop().isNone() or !bytes.toString().unwrap().isEmpty()) { return 9; }
    bytes.push(65);
    if (bytes.pop().unwrap() != 65) { return 10; }
    let changing = new Changing();
    print(changing);
    if (changing.calls != 1) { return 11; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let output = compile(
            temporary.path(),
            &format!("bytes{optimization}"),
            program,
            &[optimization],
        );
        assert_eq!(run(&output).stdout, b"x");
    }
}

const MEMORY_PROGRAM: &str = r#"
from "std:core/mem" import copy, move, fill, compare;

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
from "std:core/math" import abs, min, max;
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
            format!(
                "@no_alloc;\n@no_main;\nfrom \"std:core/math\" import {item};\nfunc test() {{}}\n"
            ),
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
from "std:core/algorithm" import all, any, findIndex, count, fold, forEach;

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
        "pub from \"std:site\" import String, string, print, println;\npub from \"std:core/algorithm\" import all, fold;\n",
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
    let value: ForwardString = ForwardString.fromLiteral("链😀");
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
from "std:alloc/string" import String;
func main() -> usize {
    let empty = new String();
    let message = empty + String.fromLiteral("裸机😀") + String.fromInteger(42);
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
        "@no_std;\n@no_main;\nfrom \"std:sys/ffi\" import write;\nfunc main() {}\n",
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
#include <stdint.h>
#include <sys/syscall.h>
#include <sys/types.h>
#include <unistd.h>

static int calls = 0;
int recordedWrites(void) { return calls; }
int64_t novella_host_syscall(uint64_t number, uint64_t fd, uint64_t bytes,
    uint64_t length, uint64_t fourth, uint64_t fifth, uint64_t sixth) {
    ++calls;
    if (number != SYS_write) { return -22; }
    if (calls == 1) { return -4; }
    if (length == 0) { return 0; }
    return syscall(SYS_write, (int)fd, (const void *)(uintptr_t)bytes, (size_t)1);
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
        expected.len() + 1
    );
    let executable = compile(
        temporary.path(),
        "short-write",
        &source,
        &["--link-object", object.to_str().expect("短写对象路径")],
    );
    assert_eq!(run(&executable).stdout, expected.as_bytes());
}
