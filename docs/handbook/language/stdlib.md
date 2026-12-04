# 标准库

模块层级由仓库 `std/modules.toml` 声明；目录表达职责，层级表达允许依赖。

| 层级 | 模块 | 能力 |
| --- | --- | --- |
| core | `std:core/cstr`、`std:core/utf8`、`std:core/hash` | 静态 UTF-8 文本、严格校验与哈希 |
| core | `std:core/math`、`std:core/bits`、`std:core/mem`、`std:core/algorithm` | 数值、位运算、字节区间和泛型算法 |
| alloc | `std:alloc/string`、`std:alloc/bytes`、`std:alloc/option`、`std:alloc/result`、`std:alloc/utf16` | 托管字符串、字节缓冲区、结果类型和 Windows 宽字符边界转换 |
| alloc | `std:collections/vector`、`std:collections/map`、`std:collections/set`、`std:collections/deque`、`std:collections/heap`、`std:path`、`std:convert` | 容器、路径词法操作和有检查的整数解析 |
| std | `std:io`、`std:io/handle`、`std:io/error` | 标准输出、拥有型句柄和 I/O 错误码 |
| std | `std:fs`、`std:env`、`std:net`、`std:process` | 文件、命令行参数、环境变量、网络和子进程 |
| std | `std:time`、`std:random`、`std:site` | 时钟、睡眠、系统随机源和默认环境 |
| std | `std:sys/*` | runtime、宿主系统调用与平台 ABI 边界 |

`@no_std` 禁止导入 std 层，但 managed runtime 下仍可使用 alloc；`@no_alloc` 隐含
`@no_std`，只允许 core。没有列入清单的模块按 std 层处理。`std:sys/ffi` 属于 alloc，
仅声明通用 runtime 的分配、释放和终止入口，不等同于完整 libc 绑定。
`std:exception` 同样没有对应目录：它是编译器内建的静态异常根，不参与分层清单，
`@no_std` 下也不可用。规则见[异常与错误传播](../reference/exceptions.md)。

普通入口默认使用 `std:site` 重导出的 `CStr`、`Text`、`String`、`string`、`print` 与
`println`。显式导入仍可用于限定来源或控制 `@no_std` 环境中的依赖。

模块级接口与示例分布在下列页面：
[文本原语](../library/text-core.md)、[字符串](../library/string.md)、
[可选值与错误](../library/option-result.md)、[字节与宽字符](../library/bytes.md)、
[容器](../library/collections.md)、[路径与解析](../library/path-convert.md)、
[标准输出](../library/io.md)、[文件、进程与网络](../library/system.md)、
[数学](../library/math.md)、[位运算](../library/bits.md)、[原始内存](../library/mem.md)、
[区间算法](../library/algorithm.md)、[系统边界](../library/sys.md)、
[外部声明](../library/ffi.md)、[默认环境](../library/site.md)。

## UTF-8 文本

普通和 raw 字符串字面量是静态、只读的 `CStr`，数据使用 UTF-8，末尾附加 NUL，
而公开长度不含这个终止字节。它们无需分配，可在安全代码中传给 `Text` 接口；
想要拥有型字符串时调用安全的 `String.fromLiteral(literal)`。该复制保留嵌入的 NUL，
长度感知的 Novella API 仍能处理完整内容；传给传统 C 字符串接口时，NUL 后内容会被截断。

```novella
func main() -> int {
    let text = String.fromLiteral("A😀B");
    println(f"bytes={text.length()}, scalars={text.charCount()}");
    println(text.slice(1, 4));
    return 0;
}
```

| API | 单位或保证 |
| --- | --- |
| `length()`、`byteLength()` | UTF-8 字节数 |
| `charCount()` | Unicode 标量值数，不是字素簇数 |
| `codeUnitAt(index)`、`text[index]` | 有边界检查的单个 `u8`；下标是字节偏移 |
| `slice(start, length)` | 按字节偏移复制；起止位置必须是 UTF-8 字符边界 |
| `String.fromLiteral(CStr)` | 安全复制编译期字面量，保留嵌入 NUL |
| `String.fromUtf8(ptr, length)` | unsafe 原始内存入口；验证完整 UTF-8 后复制 |

`CStr.get(index)` 可安全地按字节读取并返回是否成功；暴露裸指针或未经检查地读写缓冲区
才需要 `unsafe`。字节串 `b"..."` 是 `u8` 数据，不是 `String`。详见[String](../library/string.md)。

## 外部与平台边界

标准库优先由 Novella 实现算法、缓冲区、解析、转码和错误处理。Linux 的多项系统能力
直接使用 syscall；macOS 通过 libSystem 的稳定 ABI；Windows 使用 Win32。网络、进程和
文件等后端覆盖并不完全相同，不能仅凭模块存在就推断所有操作系统都已支持，见
[实现边界](../compiler/status.md)与[文件、进程与网络](../library/system.md)。

core 不分配、不访问 OS；alloc 需要托管运行时；std 需要宿主环境。`unsafe` 接口的
内存前提仍由调用方负责，安全字面量与安全的高层字符串 API 无需 `unsafe`。
