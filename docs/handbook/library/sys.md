# 系统边界：`std:sys/*`

`std:sys/*` 是标准库内部与宿主系统之间的边界，不是面向应用的稳定 API。
应用代码应使用 `std:fs`、`std:env`、`std:net`、`std:process`、`std:time`、`std:random`；
这些高层模块在 Novella 中完成缓冲、重试、编码与错误映射，只在最外层调用本节函数。

## 共同约定

- 跨边界函数均为 `unsafe func` 或 `extern`，调用方保证指针可读、长度正确、资源所有权清晰。
- 平台原语以 `i64` 返回，负值表示 `-errno`；缓冲区与重试策略留在调用方。
- 平台目录通过 `@cfg` 修饰导入，关闭的导入不会加载文件，也不会引入对应目标的内建声明。
- 同一 `novella_host_*` 名字在不同平台有各自实现，签名一致，语义按平台文档执行。

| 模块 | 职责 |
| --- | --- |
| `std:sys/host` | 汇总各平台后端，按 `target_os` 选择实现，供高层模块统一调用 |
| `std:sys/text` | 把 Novella 缓冲区转换为可传给 C 的 NUL 结尾参数，并检查内嵌 NUL |
| `std:sys/console` | 标准流写出：Linux syscall、macOS `write`、Windows 控制台/重定向两路 |
| `std:sys/args` | 原始命令行参数：POSIX 保留宿主字节，Windows 严格解析 UTF-16 命令行 |
| `std:sys/environment` | 读取环境变量的原始字节；Windows 版本内部完成宽字符转换 |
| `std:sys/linux` | 文件、目录、socket、时钟、随机源等 syscall 封装 |
| `std:sys/linux/abi` | Linux 内核结构与必要的 glibc 外部声明 |
| `std:sys/linux/numbers` | 按架构区分的系统调用号，当前覆盖 x86_64 与 AArch64 |
| `std:sys/linux/process` | `pipe`、`spawn`、`wait`、`kill`、`pid` 与 pipe 就绪轮询 |
| `std:sys/windows/abi` | Win64 / ARM64 的 `HANDLE`、`DWORD` 约定与错误码映射 |
| `std:sys/windows/args` | 按 Windows 命令行规则把 UTF-16 命令行拆成 UTF-8 参数 |
| `std:sys/windows/system` | 目录、环境、时钟、睡眠与 BCrypt 随机源 |
| `std:sys/macos/system` | 稳定的 libSystem ABI：目录、环境、时钟、睡眠与 `getentropy` |

`std:sys/ffi` 单独承担托管运行时的分配与终止入口，归 alloc 层，见
[外部声明](ffi.md)。

## `std:sys/host`

`novella_host_*` 函数按职责分组：文件（`open`/`read`/`write`/`seek`/`sync`）、
元数据与目录（`metadata`/`dir_open`/`dir_next`/`dir_close`）、进程环境
（`cwd`/`getenv`/`setenv`/`path`）、时间与随机（`clock`/`sleep`/`random`）、
网络（`socket`/`lookup`/`accept`/`port`/`timeout`/`sendto`/`recvfrom`）、
进程（`spawn`/`wait`/`kill`/`pid`/`pipe`/`ready`）。

这些函数不做参数校验、不重试、不缓冲；例如 `novella_host_write` 返回实际写出的字节数，
短写由调用方循环补齐。宿主后端未覆盖的能力不会声明同名函数，引用它的高层模块
只在支持该平台的构建中可用。

## `std:sys/text`

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `cBytes(value)` | `Result<Bytes, i32>` | 复制字节并追加 NUL；含内嵌 NUL 返回 `22` |
| `cText(text)` | `Result<Bytes, i32>` | 先转为字节再执行同样检查 |

返回的缓冲区由调用方拥有，可安全交给需要 NUL 结尾的 C 接口；
它不会借用原缓冲区的指针，因此原缓冲区扩容或释放都不影响结果。

## `std:sys/console`

`writeBytes(fd, bytes, length)` 把整段字节写到指定描述符并返回实际写入量。
Linux 与 macOS 版本在 `EINTR` 时重试，macOS 调用 libSystem 的 `write`；
Windows 对控制台句柄使用 `WriteConsoleW` 并预先把 UTF-8 转成 UTF-16，
对重定向句柄使用 `WriteFile` 保留 UTF-8 字节。传入的 `fd` 必须是调用方已确认有效的描述符。
Windows 版本只处理 `0`、`1`、`2` 三个标准流描述符，其他值直接失败。

## `std:sys/args` 与 `std:sys/environment`

`arguments()` 返回 `Result<Vector<Bytes>, i32>`：POSIX 直接保存宿主 `argv` 字节，
Windows 从单一命令行字符串解析，两条路径都保留无法解码为 UTF-8 的原始数据。
`environment.get(name)` 接受 NUL 结尾的字节串并返回 `Result<Option<Bytes>, i32>`，
变量不存在时是成功的 `None`，不是错误。

需要文本时由 `std:env` 做 UTF-8 校验；直接使用本层可以保留任意字节，
但必须自行处理编码与生命周期。

## 错误码域

Linux 与 macOS 返回 `-errno`，与 `std:io/error` 的常量一致。
Windows 的 Win32 错误先经 `errorCode` 映射常见值，其余保留在 `131072 + code` 域，
避免与 POSIX 码冲突；DNS 错误用 `std:io/error` 的 `isDnsError` 判定。
高层模块把负值取反后放进 `Result<T, i32>`，应用层看到的就是这些稳定码。
