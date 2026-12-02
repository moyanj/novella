# 文本原语：`std:core/cstr`、`std:core/utf8`、`std:core/hash`

三个模块属于 core 层，不分配内存、不调用 OS，可在 `@no_std` 与 `@no_alloc`
环境使用。它们提供上层字符串、字节校验和哈希表的公共基础，本身不构造拥有型字符串。

## `Text` 与 `CStr`

`Text` 是只读字节序列协议，只声明两个成员：

| 成员 | 签名 | 说明 |
| --- | --- | --- |
| `length` | `func (self) -> usize` | UTF-8 字节数，不含末尾 NUL |
| `unitAt` | `unsafe func (self, index: usize) -> u8` | 读取指定字节，调用方保证下标有效 |

`CStr` 与 `String` 都实现 `Text`，因此泛型接口写 `T: Text` 即可同时接受静态字面量和
拥有型字符串。`CStr` 是编译器写入只读数据的静态值：末尾附加 NUL，公开长度不含它，
字段私有，安全代码无法伪造长度、改写数据或制造悬垂引用。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `length()` / `byteLength()` | `usize` | 字节数 |
| `isEmpty()` | `boolean` | 长度是否为零 |
| `get(index)` | `(boolean, u8)` | 安全读取；越界返回 `(false, 0)`，不访问越界地址 |
| `equals(other)` | `boolean` | 逐字节比较两个 `CStr` |
| `unitAt(index)` | `u8` | unsafe：不检查越界 |
| `asPointer()` | `u8*` | unsafe：获得只读 NUL 结尾指针，不能写入或释放 |

```text
from "std:alloc/option" import Option, some, none;
from "std:core/cstr" import CStr;

func firstSpace(text: CStr) -> Option<usize> {
    let index: usize = 0;
    while (index < text.length()) {
        let (present, byte) = text.get(index);
        if (present and byte == 32) { return some<usize>(index); }
        index += 1;
    }
    return none<usize>();
}
```

需要反复安全检查边界时用 `get`；确认下标有效后可在 `unsafe` 块中使用 `unitAt` 避免
重复判断。把 `CStr` 交给 C 接口时按 NUL 截断，嵌入 NUL 之后的内容会丢失，
因此长度感知的 Novella 接口优先。

## `std:core/utf8`：严格解码

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `decode(bytes, length)` | `DecodeResult` | 解码首字符；非法或截断时 `valid` 为 `false` |
| `validPrefix(bytes, length)` | `usize` | 首个非法字节偏移；完全合法时返回 `length` |
| `isValid(bytes, length)` | `boolean` | 是否整体为合法 UTF-8 |

`DecodeResult` 公开 `valid`、`codepoint`（标量值）和 `width`（字节宽度）。
解码拒绝过长编码、代理码点 `U+D800..U+DFFF`、超过 `U+10FFFF` 的值和截断序列；
合法编码的最小宽度由首字节范围决定，不能由调用方压缩。

```text
from "std:alloc/bytes" import Bytes;
from "std:core/utf8" import isValid;

func isUtf8(value: Bytes) -> boolean {
    unsafe { return isValid(value.asPointer(), value.length()); }
}
```

三个接口都是 unsafe：调用方保证前 `length` 个字节可读；长度为零时允许空指针，
此时 `validPrefix` 返回 `0`，`isValid` 为 `true`。

## `std:core/hash`：非加密哈希

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `text<T: Text>(value)` | `u64` | 对 UTF-8 字节做 FNV-1a |
| `integer(value)` | `u64` | 对 `i64` 做混合散列 |

两者用于 `std:collections/map` 与 `std:collections/set` 的非对抗性场景。
FNV-1a 的碰撞分布不抵御人为构造，外部可控输入应换用抗碰撞方案。
相同内容必须得到相同哈希，这是哈希表正确性的前提；相等函数仍需由调用方提供。

```text
from "std:core/hash" import text;

func main() -> int {
    let seed = text("novella");
    println(f"hash={seed}");
    return 0;
}
```
