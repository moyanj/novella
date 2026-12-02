# 基础语法

## 声明与类型

```text
let count: i32 = 3;
const limit: i32 = 10;
let label = "novella";
```

`let` 声明可赋值变量，`const` 必须初始化且之后不可赋值。
语句以分号结束；注释使用 `//`。

| 类型 | 含义 |
| --- | --- |
| `i8`、`i16`、`i32`、`i64` | 有符号整数 |
| `u8`、`u16`、`u32`、`u64` | 无符号整数 |
| `isize`、`usize` | 目标指针宽度的整数 |
| `int`、`float` | 分别是 `i32`、`f32` 的别名 |
| `boolean` | 布尔值 `true` / `false` |
| `String`、`string` | 默认环境中的字符串类及其别名 |
| `T*`、`T[]`、`(T, U)` | 指针、数组、元组 |

赋值、传参和返回时可进行同符号无损整数扩宽；窄化或跨符号转换使用 `as`。
表达式运算不会把任意混合位宽自动统一；写 `i64` 与 `i32` 的算术时先明确转换。
浮点能力还受目标限制，裸机目标默认禁用浮点。

## 函数与分支

```text
func absolute(value: i32) -> i32 {
    if (value < 0) {
        return -value;
    } else {
        return value;
    }
}
```

条件带圆括号；多分支使用 `elif`。返回类型可写 `-> T`，也可写 `: T`。
普通有体函数可推导返回类型；递归推导环应补显式注解。

## 循环

```text
func sum() -> i32 {
    let total: i32 = 0;
    for (index: i32 = 0; index < 4; index++) {
        total += index;
    }
    for (value in [1, 2, 3]) {
        total += value;
    }
    return total;
}
```

C 风格 `for` 的初始化段不写 `let`。`while` 同样要求圆括号，
`break` 退出循环，`continue` 进入下一轮；C 风格循环的 `continue` 仍执行 step。
自增与自减只支持后缀形式。

## match 与 lambda

```text
func main() -> int {
    let twice = (value: i32) => value * 2;
    let label = match twice(3) {
        case 6 => "six"
        default => "other"
    };
    println(label);
    return 0;
}
```

值 `match` 应提供 `default`，各分支须有一致结果类型。
上例 lambda 无捕获，可以降级为原生函数；捕获外部局部变量的闭包不应视为已支持。

## 字符串与数组

```text
let greeting = f"count = {3}";
let raw = r"不解释 \n";
let values: i32[] = [1, 2, 3];
let pair = (1, "one");
let (number, name) = pair;
```

数组元素类型一致；空数组需要上下文类型。当前数组参数不携带长度，
不能假定存在通用 `.length` 属性。字符串是独立的托管类型，
字符串 `length()` 返回 UTF-8 字节数，`charCount()` 返回 Unicode 标量值数；详见[标准库](stdlib.md)。
