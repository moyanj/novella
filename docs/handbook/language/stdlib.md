# 标准库

## 三层能力

标准库的模块层级由仓库 `std/modules.toml` 统一声明。

| 层级 | 当前模块 | 环境要求 |
| --- | --- | --- |
| core | [math](../library/math.md)、[mem](../library/mem.md)、[bits](../library/bits.md)、[algorithm](../library/algorithm.md) | 不依赖堆或 OS；部分浮点接口按目标裁剪 |
| alloc | [ffi](../library/ffi.md)、[string](../library/string.md) | 需要托管运行时能力 |
| std | [io](../library/io.md)、[site](../library/site.md) | 需要宿主 libc / OS |

默认环境通过 `site` 提供 `String`、`string`、`print`、`println`。
`@no_std;` 禁止 std 层，仍可在 managed 运行时下使用 alloc；
`@no_alloc;` 隐含 `@no_std;`，仅允许 core 层。
未在清单声明的模块按 std 层处理。

## 字符串

`String` 使用 UTF-16 存储，UTF-8 输出发生在系统边界。

```text
func main() -> int {
    let text = "hé😀";
    println(f"units={text.length()}");
    println(f"scalars={text.charCount()}");
    println(f"storageBytes={text.byteLength()}");
    println(text.slice(1, 1));
    return 0;
}
```

| 接口 | 单位或含义 |
| --- | --- |
| `length()` | UTF-16 码元数 |
| `charCount()` | 合并合法 UTF-16 代理对后的计数；不等于字素簇数 |
| `byteLength()` | UTF-16 存储字节数，即码元数乘以每码元字节数 |
| `slice(start, length)` | 按 UTF-16 码元截取 |
| `text[index]` / `codeUnitAt(index)` | 带检查的码元读取 |
| `unitAt(index)` | 不安全的码元读取 |

包含 emoji、组合附加符号的文本尤其需要区分这些单位。
不能把 `charCount()` 当作光标移动或视觉字符切分的完整实现。
`byteLength()` 也不是 UTF-8 输出长度；输出缓冲区应遵守 `writeUtf8` 的接口契约。

## 内存与区间算法

`std:mem` 提供 `copy`、`move`、`fill` 和 `compare`。
这些是 `pub unsafe func`：调用者保证源可读、目标可写以及区间长度合法。
`copy` 禁止部分重叠但允许完全相同；`move` 支持重叠。
零长度不访问内存。

`std:algorithm` 提供 `all`、`any`、`findIndex`、`count`、`fold`、`forEach`，
使用泛型单态化与回调，不自动分配。当前 `T[]` 参数退化为不携带长度的指针，
因此接口显式接收 `length: usize`，并要求 `unsafe` 调用。

## 外部边界

标准库外部声明集中于 `std:ffi`：分配、释放、中止和宿主 `write`。
标准库大部分算法本身使用 Novella 编写。模块导入、运行时选择和链接要求是不同检查层，
不能以“没有显式调用 libc”推断最终机器码没有内存 helper 依赖。
