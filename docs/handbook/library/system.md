# 系统模块与容器

系统 API 按职责拆分到独立的 `std:` 模块；可恢复操作通常返回 `Result<T, i32>`，其中错误码
由平台边界映射。字节 API 用于不保证 UTF-8 的 OS 参数和文件数据，文本 API 会验证编码。

## 文件与路径 {#files-and-paths}

| 模块 | 主要接口 |
| --- | --- |
| `std:fs` | `read` / `readText`、`write` / `writeText`、`metadata`、`readDir` / `readDirBytes`、创建/删除目录、删除/重命名文件 |
| `std:fs` 的 `File` 类型 | `open`、`read`、`readToEnd`、`writeAll`、`writeText`、`seek`、`sync`、`close` |
| `std:path` | `Path.fromText`、`join`、`components`、`fileName`、`parent`、`extension` |
| `std:alloc/bytes` | 可增长字节缓冲区、指针复制、UTF-8 校验与转换 |

`File.open(path, mode)` 的 `mode` 为整数：`0` 读取、`1` 创建并截断、`2` 追加、`3` 排他创建。
`seek(offset, origin)` 的 `origin` 为 `0` 文件起点、`1` 当前游标、`2` 文件末尾。
`readText` 会拒绝非法 UTF-8，二进制文件使用 `Bytes`。`Path` 执行词法操作，不代表路径已
存在，也不消解符号链接或执行文件系统查询。

## 命令行与进程环境

`std:env` 提供 `args()` / `argsBytes()`、`var()` / `varBytes()`、当前目录读取与修改。
文本版本校验 UTF-8；字节版本保留无法解码的 OS 数据。环境变量修改接口声明为 unsafe，
因为它会改变进程级全局状态并要求 C 字符串边界符合前提。

`std:process` 提供当前进程 `id()`、`Command.create(program)`、设置参数和工作目录、
`spawn()`、等待与 kill、同步 `status()` 以及带 stdout/stderr 的 `output()`。
命令参数分别以元素传入，不由模块自动执行 Shell 字符串解析。子进程输出是 `Bytes`，
需要文本时应自行验证 UTF-8。

## 网络、时间与随机数 {#network-time-random}

| 模块 | 主要接口 |
| --- | --- |
| `std:net` | DNS `lookupHost`、`TcpStream.connect`、`TcpListener.bind/accept`、`UdpSocket.bind/connect/send/receive` |
| `std:time` | `monotonicNanos`、`unixNanos`、`sleepMillis` |
| `std:random` | `bytes`、`nextU64`、无偏范围采样 `below` |

网络读写以 `Bytes` 为基础；超时、连接错误和系统随机源错误通过 `Result` 报告。这里的
随机 API 面向宿主系统随机源；它不提供可复现种子或密码学协议封装。

## 容器

`std:collections` 当前含 `Vector`、`Map`、`Set`、`Deque` 和 `Heap`，均属于 alloc 层；
这些容器使用托管分配能力。容器实际方法与类型约束以各自模块公开声明为准。需要无堆代码时，
使用固定大小数组和 `std:core/algorithm`，并留意该模块的区间函数是 unsafe。

## 平台覆盖

上述模块在 Novella 中实现缓冲区管理、编码校验、错误结果及高层接口；系统调用由各目标后端
提供。Linux x86_64/AArch64 覆盖文件、目录、DNS、socket 与进程；Windows/macOS 当前只
覆盖基础环境、时钟、睡眠、随机和标准输出，完整文件、网络、进程后端仍待移植。不要把模块
文件存在误读为所有目标都能链接或运行，详见[实现边界](../compiler/status.md)。
