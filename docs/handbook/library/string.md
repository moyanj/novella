# std:string：字符串

`String` 是拥有 UTF-16 缓冲区的托管 class，属于 alloc 层。普通宿主程序通过默认环境获得
`String` 与 `string` 别名；显式导入可写 `from "std:string" import String;`。
它不是 `u8*`，内部存储也不是以零字节终止的 UTF-8 C 字符串。

## 创建与格式化

| 接口 | 输入 | 结果 |
| --- | --- | --- |
| `new String()` | 无 | 空串 |
| `String.fromInteger(value)` | `i64` | 有符号十进制文本 |
| `String.fromUnsigned(value)` | `u64` | 无符号十进制文本 |
| `String.fromBoolean(value)` | `boolean` | 布尔文本 |
| `String.fromFloat32(value)` | `f32` | 单精度格式化 |
| `String.fromFloat64(value)` | `f64` | 双精度格式化 |

```text
func main() -> int {
    let number = String.fromInteger(-42);
    let label = "value=" + number;
    println(label);
    let expected = "value=-42";
    println(f"same={label.equals(expected)}");
    return 0;
}
```

格式化字符串把表达式结果转为字符串，适合与 `print`、`println` 配合。
浮点接口的具体格式与边界由当前实现和原生回归约束，不把它描述为另一语言格式化器的完整替代。

## 长度、索引与编码单位

| 接口 | 返回类型 | 含义 |
| --- | --- | --- |
| `length()` | `usize` | UTF-16 码元数 |
| `byteLength()` | `usize` | 内部 UTF-16 存储字节数 |
| `charCount()` | `usize` | 合并合法代理对后的计数 |
| `codeUnitAt(index)` | `u16` | 检查范围后读取码元 |
| `text[index]` | `u16` | 经下标协议进行码元读取 |
| `unitAt(index)` | `u16` | 不安全码元读取 |

`byteLength()` 当前实现是 UTF-16 存储大小，不能用于计算 UTF-8 网络包长度。
`charCount()` 不是 Unicode 字素簇分割；组合附加符号和多个码点组成的 emoji
可能仍被计为多个单位。处理光标与视觉选择需要额外文本算法。

## 比较、连接和切片

`equals(other)` 比较内容；`compare(other)` 按码元序比较，返回负、零或正值。
这不是自然语言排序规则，也不会自动进行大小写折叠或 Unicode 归一化。

`concat(other)` 与字符串 `+` 返回连接结果。
大量循环连接会产生额外字符串与分配，应根据实际场景检查成本；
不要假定已有一个通用 StringBuilder 或自动批量拼接接口。

`slice(start, length)` 的第二个参数是长度，不是结束下标。
两者均按 UTF-16 码元计数，切片位置可能切开代理对。
检查失败走运行时中止路径，不是已实现的可捕获范围异常。

## 向 UTF-8 边界写出

`unsafe writeUtf8(out: u8*) -> usize` 将内容编码到调用者提供的缓冲区，返回实际字节数。
调用方须提供至少 `length() * 3 + 4` 字节可写空间，且不能与原串存储重叠。
计算容量时还需防止整数溢出，不能直接对任意不可信长度做乘加后分配。

该接口不负责分配或释放输出存储。输出不是自动附带 C 字符串终止约定的结果，
传给外部函数时使用实际返回长度，并遵守外部接口自己的契约。
普通标准输出应优先使用[std:io](io.md)，无需手动触碰编码缓冲区。
