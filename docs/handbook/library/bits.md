# `std:core/bits`：位运算

`std:core/bits` 属于 core 层，使用固定的 `u64` 值和 `u32` 计数或位移量。
接口没有堆分配与宿主系统依赖，适合位集合、编码字段和底层状态检查。
它不自动替调用者决定一个协议字段的字节序。

## 计数与判定

| 函数 | 签名 | 边界 |
| --- | --- | --- |
| `popcount` | `(u64) -> u32` | 统计置位数量，零输入返回零 |
| `leadingZeros` | `(u64) -> u32` | 高位连续零数量；零输入返回完整位宽 |
| `trailingZeros` | `(u64) -> u32` | 低位连续零数量；零输入返回完整位宽 |
| `isPowerOfTwo` | `(u64) -> boolean` | 零不是二的幂 |

```text
from "std:core/bits" import popcount, isPowerOfTwo;

func main() -> int {
    let flags: u64 = 0b1010;
    println(f"bits={popcount(flags)}");
    if (isPowerOfTwo(0)) { return 1; }
    return 0;
}
```

不要把零的前导/尾随零结果直接当作合法数组下标，
使用返回值前应先判断调用者是否允许“没有任何置位”的情况。
返回类型是 `u32`，与 `usize` 或 `u64` 运算时仍遵守显式类型规则。

## 循环移位

`rotateLeft(value: u64, amount: u32) -> u64` 和
`rotateRight(value: u64, amount: u32) -> u64` 对位移量按位宽取模。
位移归零时直接返回原值，避免执行等于整个位宽的实际移位操作。

```text
from "std:core/bits" import rotateLeft, rotateRight;

func main() -> int {
    let original: u64 = 0x1234;
    let rotated = rotateLeft(original, 7);
    let restored = rotateRight(rotated, 7);
    if (restored != original) { return 1; }
    return 0;
}
```

循环移位会把移出的位送回另一端，与普通 `<<`、`>>` 不同。
不要用它代替带范围检查的协议字段移位，也不要把有符号整数先隐式当作无符号值使用。

## 选择表达式还是函数

单个掩码测试可直接写 `(flags & mask) != 0`；
计数、完整位宽边界和循环移位优先使用已定义的函数，避免在各模块重复实现不同边界规则。
如果协议规定较窄的有效位宽，先明确掩码和宽度，再使用这些固定 `u64` 接口。

这里的结果是抽象整数位模式，与内存中多字节整数如何排列是两件事。
序列化和寄存器访问还需要自己的字节序与硬件契约。
