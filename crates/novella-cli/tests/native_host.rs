//! 宿主标准库使用真实文件、参数、子进程和回环 socket；不依赖公网服务。
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::{
    ffi::OsStr,
    io::{BufRead, BufReader, Read, Write},
    net::{Shutdown, TcpListener, UdpSocket},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::Duration,
};

fn compile(directory: &Path, name: &str, source: &str, optimization: &str) -> PathBuf {
    let input = directory.join(format!("{name}.nov"));
    let executable = directory.join(name);
    std::fs::write(&input, source).expect("写入宿主标准库测试源码");
    let result = Command::new(env!("CARGO_BIN_EXE_novella"))
        .arg("compile")
        .arg(&input)
        .arg("-o")
        .arg(&executable)
        .arg(optimization)
        .output()
        .expect("编译宿主标准库测试");
    assert!(
        result.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    executable
}

fn successful(output: Output) -> Output {
    assert!(
        output.status.success(),
        "退出 {:?}: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
fn arguments_environment_files_processes_time_and_random_run_natively() {
    let temporary = tempfile::tempdir().expect("创建宿主测试目录");
    let source = r#"
import "std:env";
import "std:fs";
import "std:time";
import "std:random";
from "std:fs" import File;
from "std:process" import Command, id;
from "std:alloc/bytes" import Bytes;
from "std:path" import Path;
from "std:convert" import parseUnsigned, parseInteger;
func main() -> int {
    let arguments = env.args().unwrap();
    if (arguments.length() != 4 or !arguments.get(2).unwrap().equals(String.fromLiteral("中文😀"))) { return 1; }
    if (!arguments.get(3).unwrap().isEmpty()) { return 2; }
    let directory = arguments.get(1).unwrap();
    let path = directory + String.fromLiteral("/内容.bin");
    if (parseUnsigned("18446744073709551615", 10).unwrap() != 18446744073709551615) { return 42; }
    if (parseUnsigned("18446744073709551616", 10).unwrapErr() != 19) { return 43; }
    if (parseInteger("-9223372036854775808", 10).unwrap() != (-9223372036854775807 - 1)) { return 44; }
    if (parseInteger("9223372036854775808", 10).unwrapErr() != 18) { return 45; }
    if (parseUnsigned("ff", 16).unwrap() != 255 or parseUnsigned("+101", 2).unwrap() != 5) { return 46; }
    if (parseUnsigned("", 10).unwrapErr() != 0 or parseUnsigned("+", 10).unwrapErr() != 1) { return 47; }
    if (parseInteger("-1", 1).unwrapErr() != 0 or parseUnsigned("1中", 10).unwrapErr() != 1) { return 48; }
    let parsed = Path.fromText(path).unwrap();
    if (!parsed.isAbsolute() or !parsed.fileName().unwrap().equals(String.fromLiteral("内容.bin"))) { return 33; }
    if (!parsed.extension().unwrap().equals(String.fromLiteral("bin"))) { return 34; }
    if (!parsed.parent().unwrap().toString().equals(directory)) { return 35; }
    let joined = parsed.parent().unwrap().join(Path.fromText("文件.txt").unwrap());
    if (!joined.fileName().unwrap().equals(String.fromLiteral("文件.txt"))) { return 36; }
    if (Path.fromText(".bashrc").unwrap().extension().isSome()) { return 37; }
    if (Path.fromText("/").unwrap().parent().isSome() or Path.fromText("bad\0path").unwrapErr() != 22) { return 38; }
    if (!env.var("NOVELLA_HOST_TEST").unwrap().unwrap().equals(String.fromLiteral("环境😀"))) { return 3; }
    if (env.var("NOVELLA_HOST_TEST_ABSENT").unwrap().isSome()) { return 4; }
    if (env.var("NOVELLA_HOST_INVALID").unwrapErr() != 84) { return 5; }
    if (env.varBytes("NOVELLA_HOST_INVALID").unwrap().unwrap().get(0).unwrap() != 255) { return 6; }
    unsafe {
        env.setVar("NOVELLA_HOST_LOCAL", "值").unwrap();
        if (!env.var("NOVELLA_HOST_LOCAL").unwrap().unwrap().equals(String.fromLiteral("值"))) { return 7; }
        env.removeVar("NOVELLA_HOST_LOCAL").unwrap();
    }
    if (fs.writeText(path, "甲\0😀").unwrap() != 8) { return 8; }
    if (!fs.readText(path).unwrap().equals(String.fromLiteral("甲\0😀"))) { return 9; }
    let info = fs.metadata(path).unwrap();
    if (info.size != 8 or !info.isFile or info.isDirectory) { return 10; }
    let file = File.open(path, 0).unwrap();
    if (file.seek(4, 0).unwrap() != 4 or file.read(4).unwrap().length() != 4) { return 11; }
    file.close().unwrap();
    file.close().unwrap();
    if (file.read(1).unwrapErr() != 9) { return 12; }
    let append = File.open(path, 2).unwrap();
    append.writeText("!").unwrap();
    append.sync().unwrap();
    append.close().unwrap();
    if (fs.metadata(path).unwrap().size != 9) { return 13; }
    if (File.open(path, 3).unwrapErr() != 17) { return 14; }
    if (fs.read("\0ignored").unwrapErr() != 22) { return 15; }
    let invalid = new Bytes(); invalid.push(255);
    fs.write(path, invalid).unwrap();
    if (fs.readText(path).unwrapErr() != 84) { return 16; }
    let moved = directory + String.fromLiteral("/moved");
    fs.rename(path, moved).unwrap();
    if (fs.read(path).unwrapErr() != 2) { return 17; }
    if (fs.readDir(directory).unwrap().length() != 1) { return 18; }
    fs.removeFile(moved).unwrap();
    let folder = directory + String.fromLiteral("/child");
    fs.createDir(folder).unwrap();
    if (!fs.metadata(folder).unwrap().isDirectory) { return 19; }
    fs.removeDir(folder).unwrap();
    env.setCurrentDir(directory).unwrap();
    if (!env.currentDir().unwrap().equals(directory)) { return 20; }
    let command = Command.create("/usr/bin/printf").unwrap();
    command.arg("%s|%s").unwrap(); command.arg("中文 '$PATH';").unwrap(); command.arg("").unwrap();
    if (command.arg("bad\0arg").unwrapErr() != 22) { return 21; }
    let output = command.output().unwrap();
    if (!output.status.success() or !output.stderr.isEmpty()) { return 22; }
    if (!output.stdout.toString().unwrap().equals(String.fromLiteral("中文 '$PATH';|"))) { return 23; }
    let pwd = Command.create("/bin/pwd").unwrap(); pwd.currentDir("/").unwrap();
    if (!pwd.output().unwrap().stdout.toString().unwrap().equals(String.fromLiteral("/\n"))) { return 39; }
    if (!env.currentDir().unwrap().equals(directory)) { return 40; }
    if (Command.create("/does/not/exist").unwrap().status().unwrapErr() != 2) { return 24; }
    let exit = Command.create("/bin/sh").unwrap();
    exit.arg("-c").unwrap(); exit.arg("exit 7").unwrap();
    if (exit.status().unwrap().code != 7) { return 25; }
    let sleep = Command.create("/bin/sleep").unwrap(); sleep.arg("10").unwrap();
    let child = sleep.spawn().unwrap();
    if (child.id() == 0 or child.id() == id()) { return 26; }
    if (child.tryWait().unwrap().isSome()) { return 27; }
    child.kill().unwrap();
    let status = child.wait().unwrap();
    if (status.code != -1 or status.signal != 9 or status.success()) { return 28; }
    if (child.wait().unwrap().signal != 9 or child.tryWait().unwrap().isNone()) { return 29; }
    let before = time.monotonicNanos().unwrap(); time.sleepMillis(2).unwrap();
    if (time.monotonicNanos().unwrap() <= before or time.unixNanos().unwrap() == 0) { return 30; }
    if (random.bytes(32).unwrap().length() != 32 or !random.bytes(0).unwrap().isEmpty()) { return 31; }
    if (random.below(1).unwrap() != 0 or random.below(0).unwrapErr() != 22) { return 32; }
    let index: i32 = 0;
    while (index < 8) { if (random.below(17).unwrap() >= 17) { return 41; } index += 1; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let executable = compile(
            temporary.path(),
            &format!("system{optimization}"),
            source,
            optimization,
        );
        let data = temporary.path().join(format!("数据{optimization}"));
        std::fs::create_dir(&data).expect("创建数据目录");
        successful(
            Command::new(executable)
                .args([data.as_os_str(), OsStr::new("中文😀"), OsStr::new("")])
                .env("NOVELLA_HOST_TEST", "环境😀")
                .env("NOVELLA_HOST_INVALID", OsStr::from_bytes(&[255]))
                .env_remove("NOVELLA_HOST_TEST_ABSENT")
                .output()
                .expect("运行系统接口测试"),
        );
    }
}

#[test]
fn raw_arguments_and_concurrent_child_output_preserve_all_bytes() {
    let temporary = tempfile::tempdir().expect("创建参数与管道测试目录");
    let source = r#"
import "std:env";
from "std:process" import Command;
func main() -> int {
    if (env.args().unwrapErr() != 84) { return 1; }
    let raw = env.argsBytes().unwrap();
    if (raw.length() != 2 or raw.get(1).unwrap().get(0).unwrap() != 255) { return 2; }
    let command = Command.create("/bin/sh").unwrap();
    command.arg("-c").unwrap();
    command.arg("head -c 131072 /dev/zero >&2; head -c 131072 /dev/zero; exit 23").unwrap();
    let output = command.output().unwrap();
    if (output.status.code != 23 or output.status.signal != 0) { return 3; }
    if (output.stdout.length() != 131072 or output.stderr.length() != 131072) { return 4; }
    if (output.stdout.get(131071).unwrap() != 0 or output.stderr.get(131071).unwrap() != 0) { return 5; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let executable = compile(
            temporary.path(),
            &format!("raw{optimization}"),
            source,
            optimization,
        );
        successful(
            Command::new(executable)
                .arg(OsStr::from_bytes(&[255]))
                .output()
                .expect("运行非 UTF-8 参数测试"),
        );
    }
}

#[test]
fn byte_paths_preserve_non_utf8_names_and_void_main_receives_arguments() {
    let temporary = tempfile::tempdir().expect("创建字节路径目录");
    let data = temporary.path().join("data");
    std::fs::create_dir(&data).expect("创建原始文件名目录");
    std::fs::write(data.join(OsStr::from_bytes(&[255])), b"raw\0data")
        .expect("创建非 UTF-8 文件名");
    let source = r#"
import "std:env";
import "std:fs";
from "std:fs" import File;
from "std:alloc/bytes" import Bytes;
func main() {
    let arguments = env.args().unwrap();
    let directory = arguments.get(1).unwrap();
    let entries = fs.readDirBytes(directory).unwrap();
    let path = Bytes.fromText(directory);
    path.push(47); path.extend(entries.get(0).unwrap());
    let contents = File.openBytes(path, 0).unwrap().readToEnd().unwrap();
    println(contents.toString().unwrap());
    println(String.fromInteger(fs.readDir(directory).unwrapErr()));
}
"#;
    for optimization in ["-O0", "-O2"] {
        let executable = compile(
            temporary.path(),
            &format!("byte-paths{optimization}"),
            source,
            optimization,
        );
        let output = successful(
            Command::new(executable)
                .arg(&data)
                .output()
                .expect("运行字节路径测试"),
        );
        assert_eq!(output.stdout, b"raw\0data\n84\n");
    }
}

#[test]
fn tcp_and_udp_clients_exchange_binary_data_with_real_servers() {
    let temporary = tempfile::tempdir().expect("创建网络测试目录");
    for optimization in ["-O0", "-O2"] {
        let tcp = TcpListener::bind("127.0.0.1:0").expect("监听 TCP");
        let tcp_port = tcp.local_addr().expect("TCP 地址").port();
        let udp = UdpSocket::bind("127.0.0.1:0").expect("绑定 UDP");
        udp.set_read_timeout(Some(Duration::from_secs(10)))
            .expect("UDP 超时");
        let udp_port = udp.local_addr().expect("UDP 地址").port();
        let source = format!(
            r#"
from "std:net" import TcpStream, UdpSocket, lookupHost;
from "std:alloc/bytes" import Bytes;
func main() -> int {{
    if (lookupHost("localhost").unwrap().isEmpty()) {{ return 1; }}
    if (TcpStream.connect("bad\0host", 1).unwrapErr() != 22) {{ return 2; }}
    let stream = TcpStream.connect("localhost", {tcp_port}).unwrap();
    stream.setTimeoutMillis(3000).unwrap();
    stream.writeText("甲\0😀").unwrap(); stream.shutdownWrite().unwrap();
    let response = stream.readToEnd().unwrap().toString().unwrap();
    if (!response.equals(String.fromLiteral("回声\0😀"))) {{ return 3; }}
    stream.close().unwrap();
    if (stream.read(1).unwrapErr() != 9) {{ return 4; }}
    let datagram = UdpSocket.bind("127.0.0.1", 0).unwrap();
    datagram.setTimeoutMillis(3000).unwrap();
    let payload = Bytes.fromText("甲\0😀");
    datagram.sendTo(payload, "127.0.0.1", {udp_port}).unwrap();
    let reply = datagram.receive(100).unwrap();
    if (reply.port != {udp_port} or !reply.host.equals(String.fromLiteral("127.0.0.1"))) {{ return 5; }}
    if (!reply.bytes.toString().unwrap().equals(String.fromLiteral("甲\0😀"))) {{ return 6; }}
    let connected = UdpSocket.connect("127.0.0.1", {udp_port}).unwrap();
    connected.setTimeoutMillis(3000).unwrap();
    connected.send(new Bytes()).unwrap();
    if (!connected.receive(0).unwrap().bytes.isEmpty()) {{ return 7; }}
    connected.send(payload).unwrap();
    if (connected.receive(1).unwrapErr() != 90) {{ return 8; }}
    return 0;
}}
"#
        );
        let executable = compile(
            temporary.path(),
            &format!("clients{optimization}"),
            &source,
            optimization,
        );
        let tcp_worker = thread::spawn(move || {
            let (mut connection, _) = tcp.accept().expect("接受 TCP");
            connection
                .set_read_timeout(Some(Duration::from_secs(10)))
                .expect("TCP 超时");
            let mut request = Vec::new();
            connection.read_to_end(&mut request).expect("读取 TCP");
            assert_eq!(request, "甲\0😀".as_bytes());
            connection
                .write_all("回声\0😀".as_bytes())
                .expect("响应 TCP");
            connection
                .shutdown(Shutdown::Write)
                .expect("关闭 TCP 写方向");
        });
        let udp_worker = thread::spawn(move || {
            let mut buffer = [0; 128];
            for _ in 0..3 {
                let (length, address) = udp.recv_from(&mut buffer).expect("接收 UDP");
                udp.send_to(&buffer[..length], address).expect("响应 UDP");
            }
        });
        let output = Command::new(executable).output().expect("运行网络客户端");
        tcp_worker.join().expect("TCP 线程");
        udp_worker.join().expect("UDP 线程");
        successful(output);
    }
}

#[test]
fn novella_listener_accepts_a_real_client_and_releases_the_port() {
    let temporary = tempfile::tempdir().expect("创建监听器测试目录");
    let source = r#"
from "std:net" import TcpListener;
func main() -> int {
    let listener = TcpListener.bind("127.0.0.1", 0).unwrap();
    listener.setTimeoutMillis(5000).unwrap();
    println(String.fromUnsigned(listener.localPort().unwrap() as u64));
    let connection = listener.accept().unwrap();
    connection.setTimeoutMillis(5000).unwrap();
    let bytes = connection.readToEnd().unwrap();
    connection.writeAll(bytes).unwrap();
    connection.close().unwrap();
    listener.close().unwrap();
    if (listener.accept().unwrapErr() != 9) { return 1; }
    return 0;
}
"#;
    for optimization in ["-O0", "-O2"] {
        let executable = compile(
            temporary.path(),
            &format!("listener{optimization}"),
            source,
            optimization,
        );
        let mut child = Command::new(executable)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("运行监听器");
        let stdout = child.stdout.take().expect("读取监听端口");
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        reader.read_line(&mut line).expect("读取端口行");
        let port: u16 = line.trim().parse().expect("解析端口");
        let mut stream =
            std::net::TcpStream::connect(("127.0.0.1", port)).expect("连接 Novella 监听器");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("设置客户端超时");
        stream
            .write_all("中文\0echo".as_bytes())
            .expect("发送二进制消息");
        stream.shutdown(Shutdown::Write).expect("发送 EOF");
        let mut response = Vec::new();
        stream.read_to_end(&mut response).expect("读取回声");
        assert_eq!(response, "中文\0echo".as_bytes());
        successful(child.wait_with_output().expect("等待监听器退出"));
    }
}

#[test]
fn hosted_modules_are_rejected_in_no_std_and_no_alloc_programs() {
    let temporary = tempfile::tempdir().expect("创建宿主分层测试目录");
    for directive in ["no_std", "no_alloc"] {
        for module in [
            "env",
            "fs",
            "net",
            "process",
            "time",
            "random",
            "io/handle",
            "sys/host",
            "sys/args",
        ] {
            let source = temporary.path().join("denied.nov");
            std::fs::write(
                &source,
                format!("@{directive};\n@no_main;\nimport \"std:{module}\";\n"),
            )
            .expect("写入分层反例");
            let result = Command::new(env!("CARGO_BIN_EXE_novella"))
                .arg("check")
                .arg(source)
                .args(["--target", "x86_64-unknown-none-elf"])
                .output()
                .expect("检查裸机分层边界");
            assert!(!result.status.success(), "{directive}: {module}");
            assert!(
                String::from_utf8_lossy(&result.stderr).contains("NVL3009"),
                "{module}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
        }
    }
    let executable = compile(
        temporary.path(),
        "alloc-path-parse",
        r#"@no_std;
from "std:path" import Path;
from "std:convert" import parseInteger;
func main() -> int {
    if (!Path.fromText("/a/b").unwrap().isAbsolute()) { return 1; }
    if (parseInteger("-123", 10).unwrap() != -123) { return 2; }
    return 0;
}
"#,
        "-O2",
    );
    successful(
        Command::new(executable)
            .output()
            .expect("运行 no_std 路径与解析"),
    );
}
