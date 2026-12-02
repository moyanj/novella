# std:site：默认环境

`std:site` 是普通程序的默认环境模块，属于 std 层。
它不实现另一套字符串或输出，而是重新导出已有声明，
使最小程序可以直接使用 `String`、`string`、`print`、`println`。

## 导出内容

| 名字 | 来源 | 含义 |
| --- | --- | --- |
| `String` | `std:string` | 托管 UTF-16 字符串 class |
| `string` | `std:string` | 同一类型的别名 |
| `print` | `std:io` | 输出文本 |
| `println` | `std:io` | 输出文本并换行 |

```text
func greet(name: string) -> String {
    return "Hello, " + name;
}

func main() -> int {
    println(greet("Novella"));
    return 0;
}
```

`String` 与 `string` 指向同一个类型，大小写差异不会创建新的存储表示。
显式导入 `from "std:site" import println;` 也可通过这层公开转发取得输出函数。

## 名字遮蔽

用户局部声明优先于默认环境绑定。
若需要避免同名冲突，可显式具名导入并改名，或在自己的模块边界选择更清楚的名字。
声明一个同名 `String` class 不会获得标准字符串类型的编译器特殊身份。

## 限制环境

`@no_std` 或 `@no_alloc` 入口不再依赖普通 std 层默认环境。
需要何种类型或函数，应在允许的层级内显式导入，并检查最终运行时要求。
例如 `@no_std` 配合 managed 仍可使用 alloc 层字符串，但不能由此推断宿主输出可用。

需要不分配、无宿主依赖的代码时，从 core 层模块开始；需要裸机入口时，还须处理目标、
启动和链接。参见[标准库分层](../language/stdlib.md)与[目标指南](../tooling/targets.md)。
