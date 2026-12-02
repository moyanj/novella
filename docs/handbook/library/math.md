# `std:core/math`：数值工具

`std:core/math` 属于 core 层。整数工具跨当前目标可用，浮点函数与常量通过
`@cfg(target_has_float)` 裁剪。它由 Novella 实现，不以“接口名字类似数学库”承诺完整 libm 兼容。

## 整数函数

| 函数 | 签名 | 说明 |
| --- | --- | --- |
| `abs` | `(i64) -> u64` | 结果用无符号表示，覆盖有符号最小值的幅值 |
| `min` | `(i64, i64) -> i64` | 较小值 |
| `max` | `(i64, i64) -> i64` | 较大值 |

```text
from "std:core/math" import abs, min, max;

func main() -> int {
    let value: i64 = -7;
    println(f"magnitude={abs(value)}");
    println(f"low={min(value, 0)}, high={max(value, 0)}");
    return 0;
}
```

注意 `abs` 的返回类型是 `u64`，不能不经审查就赋回 `i64`。
若业务需要有符号结果，应先判断结果范围再进行显式转换。
`min` 与 `max` 当前不是对所有数值类型通用的泛型函数。

## 浮点函数与常量

| 名称 | 类型或签名 | 行为 |
| --- | --- | --- |
| `PI`、`E` | `f64` 常量 | 圆周率与自然常数的双精度近似 |
| `fabs` | `(f64) -> f64` | 清除符号位，保留 NaN 载荷位 |
| `trunc` | `(f64) -> f64` | 向零截断 |
| `floor` | `(f64) -> f64` | 向下取整 |
| `ceil` | `(f64) -> f64` | 向上取整 |
| `round` | `(f64) -> f64` | 最近整数，半值远离零 |
| `sqrt` | `(f64) -> f64` | 平方根近似实现，含特殊值处理 |

```text
from "std:core/math" import floor, ceil, round, sqrt;

func main() -> int {
    let value: f64 = -2.5;
    println(f"floor={floor(value)}, ceil={ceil(value)}");
    println(f"round={round(value)}, root={sqrt(9.0)}");
    return 0;
}
```

`round` 不是“遇到半值总取偶数”的舍入规则。金融或协议场景应先确定需求，
不要因为函数名相同就替代某个外部标准的舍入算法。

## 特殊值与精度

`trunc` 等实现专门处理 NaN、无穷与负零，避免先做不安全的浮点到整数转换。
`sqrt` 使用位模式初值与迭代，源码和原生测试对有限正数设有误差约束，
不承诺所有输入均正确舍入到理论上最近的可表示值。

检查浮点计算时，不宜只用输出字符串是否完全相同判断结果；
应根据业务选择位模式、特殊值分类或误差范围的断言。
底层实现中的位重解释也不是普通数值 `as` 转换，不能把二者混为一谈。

## 目标裁剪

裸机默认目标禁用浮点。导入模块不保证目标上存在每个公开声明，
无条件引用被 cfg 裁剪的函数会产生名字或能力错误。
代码的使用点应遵守相同条件，或为不支持浮点的目标提供明确替代路径。
