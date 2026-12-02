# `std:alloc/string`：字符串

`String` 是拥有 UTF-8 字节缓冲区的托管 class，属于 alloc 层。普通和 raw 字面量本身是
core 层的静态只读 `CStr`，不是 `String`；默认环境通过 `std:site` 提供 `String` 与小写别名
`string`。显式导入可写 `from "std:alloc/string" import String;`。

字面量自带末尾 NUL 以兼容 C ABI，公开长度不包含它。普通 Novella 文本 API 使用显式长度，
所以嵌入的 `\0` 不会截断 `CStr`/`String` 的长度感知操作；只有把它作为 NUL 结尾字符串
交给 C 接口时才按 C 语义在第一个 NUL 截断。使用字面量、`CStr` 安全方法或 `String` 的
安全方法都不要求调用方写 `unsafe`。

## 创建与格式化

| 接口 | 输入 | 结果 |
| --- | --- | --- |
| `String.fromLiteral(value)` | `CStr` | 安全复制 UTF-8 字面量，保留嵌入 NUL |
| `new String()` | 无 | 空串 |
| `String.fromInteger(value)` | `i64` | 有符号十进制文本 |
| `String.fromUnsigned(value)` | `u64` | 无符号十进制文本 |
| `String.fromBoolean(value)` | `boolean` | `true` 或 `false` |
| `String.fromFloat32(value)` | `f32` | 单精度文本 |
| `String.fromFloat64(value)` | `f64` | 双精度文本 |
| `String.fromUtf8(bytes, length)` | 原始字节指针与长度 | unsafe 校验并复制，返回 `(boolean, String)` |
| `String.fromCString(bytes)` | NUL 结尾指针 | unsafe 扫描、校验并复制；首个 NUL 结束输入 |

```novella
func main() -> int {
    let text = String.fromLiteral("A😀B");
    println(f"bytes={text.length()}, scalars={text.charCount()}");
    println(text.slice(1, 4));
    return 0;
}
```

格式化字符串会构造 `String`，可安全传给 `print`、`println` 等接受 `Text` 的接口。
浮点格式化的具体格式由当前实现和回归测试约束，不承诺完整兼容其他语言的格式化器。

## 长度、索引与切片

| 接口 | 返回类型 | 含义 |
| --- | --- | --- |
| `length()`、`byteLength()` | `usize` | UTF-8 字节数 |
| `charCount()` | `usize` | UTF-8 解码出的 Unicode 标量值数，不是用户感知字素簇数 |
| `codeUnitAt(index)`、`text[index]` | `u8` | 带范围检查的字节读取；下标是字节偏移 |
| `isCharBoundary(index)` | `boolean` | 判断索引是否为 UTF-8 字符边界 |
| `slice(start, length)` | `String` | 按字节偏移复制；起止必须位于字符边界 |

例如 `"A😀B"` 占 6 个 UTF-8 字节、包含 3 个 Unicode 标量值。组合附加符号和 emoji 序列
可能由多个标量组成；`charCount()` 不执行字素簇分割，也不是完整的光标移动算法。
越界或非字符边界切片会走运行时中止路径，不会产生半个 UTF-8 字符。

## 内容操作

`equals(other)` 比较 UTF-8 内容；`compare(other)` 按字节序返回负值、零或正值，不执行本地化
排序、大小写折叠或 Unicode 归一化。`concat(other)`、字符串 `+` 和 `+=` 返回拼接结果。
`startsWith`、`endsWith`、`find` 与 `contains` 接受 `Text`；`find` 返回 UTF-8 字节偏移，
未找到为 `-1`。`trimAscii()` 只去除 ASCII 空白，`split(separator)` 要求非空分隔符并保留空项。

循环中反复拼接会产生额外分配；当前模块没有通用 StringBuilder。

## 裸字节接口

`unitAt(index)` 与 `writeUtf8(out)` 是 unsafe 接口。调用者分别保证读取索引有效，或输出指针
指向足量、可写且不与原字符串重叠的缓冲区。它们只用于需要原始字节边界的底层代码；
普通输出优先使用 `std:io`。由于 `String` 已是 UTF-8，`writeUtf8` 是复制字节而不是转码。

需要静态无分配文本时直接使用 `CStr`。涉及外部指针时，应优先在安全边界处验证长度和
UTF-8，再构造 `String`；`fromUtf8` / `fromCString` 因需要读取调用方提供的指针而声明为
unsafe。`Text` 协议、`CStr` 安全方法与严格 UTF-8 检查见[文本原语](text-core.md)；
更多字面量和编码规则见[词法与字面量](../reference/lexical.md)。
