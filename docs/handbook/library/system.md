# 文件、进程与网络

系统 API 按职责拆分到独立的 `std:` 模块；可恢复操作通常返回 `Result<T, i32>`，其中错误码
由平台边界映射。字节 API 用于不保证 UTF-8 的 OS 参数和文件数据，文本 API 会验证编码。

## 文件与路径 {#files-and-paths}

便捷函数一次完成打开、读写与关闭，适合小文件；需要分段读写时使用 `File`。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `read(path)` / `readText(path)` | `Result<Bytes, i32>` / `Result<String, i32>` | 读取到 EOF；文本版本非法 UTF-8 返回 `84` |
| `write(path, bytes)` / `writeText(path, text)` | `Result<usize, i32>` | 截断后写入，返回字节数 |
| `metadata(path)` | `Result<Metadata, i32>` | `size: u64`、`isFile`、`isDirectory` |
| `readDirBytes(path)` / `readDir(path)` | `Result<Vector<Bytes>, i32>` / `Result<Vector<String>, i32>` | 只返回条目名，跳过 `.` 与 `..`，顺序由文件系统决定 |
| `removeFile` / `createDir` / `removeDir` | `Result<boolean, i32>` | 单层目录操作，不递归 |
| `rename(source, destination)` | `Result<boolean, i32>` | 同文件系统内重命名 |

| `File` 成员 | 返回 | 说明 |
| --- | --- | --- |
| `open(path, mode)` / `openBytes(path, mode)` | `Result<File, i32>` | `mode`：`0` 读取、`1` 创建并截断、`2` 追加、`3` 排他创建 |
| `read(maximum)` | `Result<Bytes, i32>` | 最多读取指定字节数，EOF 时返回空缓冲区 |
| `readToEnd()` | `Result<Bytes, i32>` | 反复读取直到 EOF |
| `writeAll(bytes)` / `writeText(text)` | `Result<usize, i32>` | 处理短写直到全部写出 |
| `seek(offset, origin)` | `Result<u64, i32>` | `origin`：`0` 起点、`1` 当前、`2` 末尾 |
| `sync()` | `Result<boolean, i32>` | 刷到存储设备 |
| `close()` | `Result<boolean, i32>` | 幂等关闭；析构也会关闭 |

`Path` 执行词法操作，不代表路径已
存在，也不消解符号链接或执行文件系统查询；构造、拼接与扩展名规则见
[路径与解析](path-convert.md)。字节缓冲区的完整接口见[字节与宽字符](bytes.md)。

## 命令行与进程环境

| `std:env` 接口 | 返回 | 说明 |
| --- | --- | --- |
| `args()` / `argsBytes()` | `Result<Vector<String>, i32>` / `Result<Vector<Bytes>, i32>` | 按宿主原样保存，首个元素是程序名；文本版本校验 UTF-8 |
| `var(name)` / `varBytes(name)` | `Result<Option<String>, i32>` / `Result<Option<Bytes>, i32>` | 变量不存在是成功的 `None`，不是错误 |
| `setVar(name, value)` / `removeVar(name)` | `Result<boolean, i32>` | unsafe：修改进程级全局状态 |
| `currentDir()` / `currentDirBytes()` | `Result<String, i32>` / `Result<Bytes, i32>` | 读取当前目录 |
| `setCurrentDir(path)` | `Result<boolean, i32>` | 修改进程当前目录 |

环境变量修改接口声明为 unsafe，因为它会改变进程级全局状态并要求 C 字符串边界符合前提；
多线程程序需自行保证期间没有其他线程访问环境。

| `std:process` 接口 | 返回 | 说明 |
| --- | --- | --- |
| `id()` | `u32` | 当前进程号 |
| `Command.create(program)` / `fromBytes(program)` | `Result<Command, i32>` | 起始参数为程序本身，不经过 Shell 解析 |
| `arg(value)` / `argBytes(value)` | `Result<boolean, i32>` | 逐个追加参数，每个元素保持独立 |
| `currentDir(path)` | `Result<boolean, i32>` | 指定子进程工作目录 |
| `spawn()` | `Result<Child, i32>` | 启动子进程 |
| `status()` | `Result<ExitStatus, i32>` | 同步等待退出状态 |
| `output()` | `Result<Output, i32>` | 捕获 stdout/stderr 后等待退出；`Output` 含 `status`、`stdout`、`stderr` |

`Child` 提供 `id()`、`tryWait()`、`wait()` 与 `kill()`；`ExitStatus` 的正常退出 `code`
为 `0..255`，信号终止时 `code` 为 `-1`、`signal` 为信号编号。丢弃 `Child` 不会自动等待
或杀死子进程，调用方必须 `wait` 回收。子进程输出是 `Bytes`，需要文本时应自行验证 UTF-8。

## 网络、时间与随机数 {#network-time-random}

| 模块与接口 | 返回 | 说明 |
| --- | --- | --- |
| `net.lookupHost(host)` | `Result<Vector<String>, i32>` | 地址列表；DNS 错误码用 `isDnsError` 判定 |
| `TcpStream.connect(host, port)` | `Result<TcpStream, i32>` | 读写、`readToEnd`、`shutdownWrite`、`localPort`、`setTimeoutMillis`、`close` |
| `TcpListener.bind(host, port)` / `accept()` | `Result<TcpListener, i32>` / `Result<TcpStream, i32>` | 监听并接受连接 |
| `UdpSocket.bind/connect/send/sendTo/receive` | `Result<_, i32>` | `receive(maximum)` 返回 `Datagram`：`bytes`、`host`、`port` |
| `time.monotonicNanos()` / `unixNanos()` | `Result<u64, i32>` | 单调时钟与 Unix 时间，纳秒 |
| `time.sleepMillis(millis)` | `Result<boolean, i32>` | 至少睡眠指定毫秒 |
| `random.bytes(length)` / `nextU64()` | `Result<Bytes, i32>` / `Result<u64, i32>` | 宿主系统随机源 |
| `random.below(upper)` | `Result<u64, i32>` | 拒绝采样消除取模偏差；`upper` 为 `0` 返回 `22` |

网络读写以 `Bytes` 为基础；超时、连接错误和系统随机源错误通过 `Result` 报告。这里的
随机 API 面向宿主系统随机源；它不提供可复现种子或密码学协议封装。

## 容器

`std:collections` 当前含 `Vector`、`Map`、`Set`、`Deque` 和 `Heap`，均属于 alloc 层。
哈希表需要调用方提供哈希与相等函数，容器不携带迭代器协议。
接口、复杂度与示例见[容器](collections.md)。可选值与错误分支见
[可选值与错误](option-result.md)。需要无堆代码时，使用固定大小数组和
`std:core/algorithm`，并留意该模块的区间函数是 unsafe。

## 平台覆盖

上述模块在 Novella 中实现缓冲区管理、编码校验、错误结果及高层接口；系统调用由各目标后端
提供。Linux x86_64/AArch64 覆盖文件、目录、DNS、socket 与进程；Windows/macOS 当前只
覆盖基础环境、时钟、睡眠、随机和标准输出，完整文件、网络、进程后端仍待移植。不要把模块
文件存在误读为所有目标都能链接或运行，详见[实现边界](../compiler/status.md)。
平台边界函数的约定见[系统边界](sys.md)。
