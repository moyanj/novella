//! 六个宿主目标必须发射真实的目标架构/格式，关闭的导入不得加载平台依赖。
use std::process::Command;

use object::{Architecture, BinaryFormat, Object};

#[test]
fn hosted_targets_emit_their_own_formats_with_utf8_arc_and_pointer_casts() {
    let temporary = tempfile::tempdir().expect("创建跨目标测试目录");
    let source = temporary.path().join("cross.nov");
    std::fs::write(&source, r#"
@cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))
import "this-platform-must-not-be-loaded.nov";
from "std:collections/vector" import Vector;
import "std:env";
import "std:time";
import "std:random";
func main() -> int {
    let arguments = env.args().unwrap();
    let directory = env.currentDir().unwrap();
    let absent = env.var("NOVELLA_CROSS_ABSENT").unwrap();
    unsafe { env.setVar("NOVELLA_CROSS_LOCAL", "中文😀").unwrap(); env.removeVar("NOVELLA_CROSS_LOCAL").unwrap(); }
    let monotonic = time.monotonicNanos().unwrap();
    let timestamp = time.unixNanos().unwrap();
    time.sleepMillis(0).unwrap();
    let entropy = random.bytes(257).unwrap();
    let text = String.fromLiteral("跨平台😀");
    let values = new Vector<String>();
    values.push(text);
    if (!values.get(0).unwrap().equals(text)) { return 1; }
    unsafe {
        let value: u64 = 123456789;
        let address = (&value) as usize;
        if (*(address as u64*) != value) { return 2; }
    }
    println(f"{text} {values.length()} {arguments.length()} {directory} {monotonic} {timestamp} {entropy.length()}");
    return 0;
}
"#).expect("写入跨目标源码");
    for (triple, format, architecture) in [
        (
            "x86_64-unknown-linux-gnu",
            BinaryFormat::Elf,
            Architecture::X86_64,
        ),
        (
            "aarch64-unknown-linux-gnu",
            BinaryFormat::Elf,
            Architecture::Aarch64,
        ),
        (
            "x86_64-pc-windows-gnu",
            BinaryFormat::Coff,
            Architecture::X86_64,
        ),
        (
            "aarch64-pc-windows-msvc",
            BinaryFormat::Coff,
            Architecture::Aarch64,
        ),
        (
            "x86_64-apple-darwin",
            BinaryFormat::MachO,
            Architecture::X86_64,
        ),
        (
            "aarch64-apple-darwin",
            BinaryFormat::MachO,
            Architecture::Aarch64,
        ),
    ] {
        for optimization in ["-O0", "-O2"] {
            let output = temporary.path().join(format!("{triple}{optimization}.o"));
            let result = Command::new(env!("CARGO_BIN_EXE_novella"))
                .arg("compile")
                .arg(&source)
                .args(["--target", triple, "--emit", "obj", optimization])
                .arg("-o")
                .arg(&output)
                .output()
                .expect("运行跨目标编译器");
            assert!(
                result.status.success(),
                "{triple} {optimization}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            let bytes = std::fs::read(&output).expect("读取目标文件");
            let file = object::File::parse(bytes.as_slice()).expect("解析目标文件");
            assert_eq!(file.format(), format, "{triple}");
            assert_eq!(file.architecture(), architecture, "{triple}");
            assert_eq!(file.kind(), object::ObjectKind::Relocatable, "{triple}");
            assert!(format == BinaryFormat::Coff || file.is_64(), "{triple}");
            assert!(file.is_little_endian(), "{triple}");
        }
    }
}

#[test]
fn disabled_platform_imports_are_not_resolved_but_enabled_ones_are() {
    let temporary = tempfile::tempdir().expect("创建条件导入测试目录");
    let input = temporary.path().join("conditional.nov");
    std::fs::write(&input, "@cfg(target_os = \"windows\")\nimport \"missing-windows-module.nov\";\nfunc main() -> int { return 0; }\n")
        .expect("写入条件导入源码");
    let linux = Command::new(env!("CARGO_BIN_EXE_novella"))
        .arg("check")
        .arg(&input)
        .args(["--target", "x86_64-unknown-linux-gnu"])
        .output()
        .expect("检查关闭的导入");
    assert!(
        linux.status.success(),
        "{}",
        String::from_utf8_lossy(&linux.stderr)
    );
    let windows = Command::new(env!("CARGO_BIN_EXE_novella"))
        .arg("check")
        .arg(&input)
        .args(["--target", "x86_64-pc-windows-gnu"])
        .output()
        .expect("检查开启的导入");
    assert!(!windows.status.success());
}
