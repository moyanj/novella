# 字节与宽字符：`std:alloc/bytes` 与 `std:alloc/utf16`

这两个模块属于 alloc 层，处理不保证 UTF-8 的字节数据和 OS 宽字符边界。
公开文本始终以 UTF-8 表示；宽字符只在调用 Win32 等使用 UTF-16 的接口时短暂出现，
不会成为 Novella 的字符串类型。

## `Bytes`

可增长字节缓冲区。与 `String` 不同，`Bytes` 不维护 UTF-8 不变量，
因此可以直接承载文件内容、套接字数据和无法解码的 OS 参数。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `new Bytes()` | `Bytes` | 空缓冲区，首次扩容分配 16 字节 |
| `length()` / `capacity()` / `isEmpty()` | `usize` / `usize` / `boolean` | 长度与容量 |
| `reserve(additional)` | 无 | 保证可追加指定字节数；分配失败中止 |
| `push(value)` / `pop()` | 无 / `Option<u8>` | 尾部追加或取出 |
| `get(index)` / `set(index, value)` | `Option<u8>` / `boolean` | 越界读返回 `None`，越界写返回 `false` |
| `clear()` / `truncate(length)` | 无 | 清空或收缩到指定长度，只改长度不释放容量 |
| `resize(length, value)` | 无 | 增长时先用 `value` 初始化新增区间，再公开新长度 |
| `extend(other)` / `clone()` | 无 / `Bytes` | 追加另一个缓冲区；`clone` 独立拥有副本 |
| `Bytes.fromText(text)` | `Bytes` | 从 `Text` 复制 UTF-8 字节 |
| `toString()` | `Result<String, usize>` | 严格校验 UTF-8；错误值为首个非法字节偏移 |
| `Bytes.fromPointer(source, length)` | `Bytes` | unsafe：复制指定范围的字节 |
| `asPointer()` | `u8*` | unsafe：仅在缓冲区存活且未扩容期间有效 |

`resize` 先初始化再公开长度，保证随后的系统调用只能写已定义范围；
`toString` 通过 `std:core/utf8` 的合法前缀检查定位错误，不会返回半个字符。
`fromPointer` 与 `asPointer` 的真实约束由调用方承担，普通文件读写无需直接使用它们。

```text
from "std:alloc/bytes" import Bytes;

func main() -> int {
    let buffer = Bytes.fromText("hi");
    buffer.push(33);
    let text = buffer.toString();
    if (text.isErr()) { return 1; }
    println(text.unwrap());
    return 0;
}
```

`toString` 返回拥有型 `String`，与原缓冲区互不共享存储。需要文本又需要继续改字节时，
在合适的时机各取一份，不要在扩容后继续持有旧指针。

## `WideString` 与 UTF-16 边界

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `toWide(text)` | `Result<WideString, i32>` | 转为以 NUL 结尾的宽字符；拒绝内嵌 NUL（`22`） |
| `toWideUnits(text)` | `Result<WideString, i32>` | 同上，但允许内嵌 NUL，供显式长度接口使用 |
| `WideString.length()` | `usize` | UTF-16 码元数，不含末尾终止符 |
| `WideString.asPointer()` | `u16*` | unsafe：仅在对象存活期间有效 |
| `fromWide(units, length)` | `Result<Bytes, i32>` | unsafe：把 UTF-16 严格转回 UTF-8 字节 |

编码按 Unicode 标量值进行：基本平面字符写一个码元，超出部分写成代理对；
孤立代理项与截断代理对在 `fromWide` 中返回 `84`。输出末尾附加一个 `0` 码元，
`length()` 不计入它。码元按小端存放，与 Win32 的 `u16*` 参数一致；
其他字节序的 ABI 需要自行调整。

```text
from "std:alloc/utf16" import toWide;

func main() -> int {
    let wide = toWide("A😀");
    if (wide.isErr()) { return 1; }
    println(f"units={wide.unwrap().length()}");
    return 0;
}
```

示例输出 `units=3`：`A` 占一个码元，`😀` 占一个代理对。
需要把宽字符结果传给系统调用时，使用 `asPointer` 并保证调用期间对象不被移动或释放。
