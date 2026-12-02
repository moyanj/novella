# `std:site`：默认环境

`std:site` 是普通程序的默认环境模块，属于 std 层。它重导出标准文本和输出 API：

| 名字 | 来源 | 含义 |
| --- | --- | --- |
| `CStr`、`Text` | `std:core/cstr` | 静态 UTF-8 文本与只读文本协议 |
| `String`、`string` | `std:alloc/string` | 同一个拥有型 UTF-8 托管字符串类型 |
| `print`、`println` | `std:io` | 输出文本；后者追加 LF |

```novella
func greet(name: string) -> String {
    return String.fromLiteral("Hello, ") + name;
}

func main() -> int {
    println(greet("Novella"));
    return 0;
}
```

普通字符串字面量是安全的 `CStr`，带显式字节长度和末尾 NUL。安全的 `String.fromLiteral`
会复制它；文本参数可直接接受 `CStr` 或 `String`。二者不会因相同拼写而成为同一种表示。

## 名字遮蔽与显式导入

用户模块中的本地声明优先于默认环境绑定。若需避免同名冲突，可显式具名导入并改名，
或通过对应模块限定来源。`std:site` 可显式导入：

```novella
from "std:site" import println, String;
```

`@no_std` 或 `@no_alloc` 入口不获得普通 std 默认环境。需要何种类型或函数，应在可用层级
中显式导入并检查 runtime 要求；`@no_std` 配合 managed 仍可使用 alloc 字符串，但不能
因此使用 std 输出。参见[标准库分层](../language/stdlib.md)。
