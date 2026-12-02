# `std:io`：输入输出

`std:io` 属于 std 层。它提供标准输出、拥有型 I/O 句柄和错误码；文件操作另见
[`std:fs`](system.md#files-and-paths)，网络流见[`std:net`](system.md#network-time-random)。

## 标准输出

| 函数 | 参数 | 行为 |
| --- | --- | --- |
| `print(message)` | `Text` | 写出所有 UTF-8 字节，不追加换行 |
| `println(message)` | `Text` | 写出所有 UTF-8 字节，再追加 LF |

```novella
from "std:io" import print, println;

func main() -> int {
    print("name: ");
    println("Novella");
    println(f"count={3}");
    return 0;
}
```

`Text` 同时接受静态 `CStr` 和拥有型 `String`。字节长度显式传给平台写出函数，因此嵌入 NUL
不会被标准输出截断。共享写出逻辑处理短写；错误或零进展会释放临时缓冲并中止，不会静默
丢弃尾部或无限循环。该接口当前不返回可恢复错误。

## 平台写出

字符串和 `io` 的共享逻辑由 Novella 编写；只有最外层写出使用平台 ABI：Linux 直接 syscall，
macOS 经 libSystem 的 `write`，Windows 控制台使用 `WriteConsoleW`、重定向句柄使用
`WriteFile`。Windows 控制台路径将 UTF-8 转为 UTF-16，重定向输出则保留 UTF-8 字节。
宿主控制台显示效果仍受终端自身配置影响。

裸机没有标准输出设备，不能仅凭 `println` 获得串口或终端。裸机程序必须自行提供输出硬件
和平台实现。

## 拥有型句柄

`std:io/handle` 提供 `Handle`、`stdin()`、`stdout()`、`stderr()`、`read(maximum)`、
`readToEnd()`、`writeAll(bytes)`、`writeText(text)` 和 `close()`。句柄为共享托管对象，
关闭会让别名一起失效；析构只关闭一次。读写失败以 `Result<_, i32>` 返回。

从原始描述符构造 `Handle` 的 `fromRaw` 是 unsafe：调用方必须把句柄所有权转交给它，
并保证外部不再关闭或替换该描述符。

错误码常量位于 `std:io/error`。高层模块返回错误值而不静默吞掉系统错误；具体系统调用和
平台覆盖以[标准库平台矩阵](../compiler/status.md)为准。
