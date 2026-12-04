# `std:alloc/option` 与 `std:alloc/result`：可选值与错误

两个模块同属 alloc 层，用于表达普通返回类型写不出的两种情况：可能没有值（`Option`）
和可能失败（`Result`）。它们都是公开 struct，可安全复制，分支由 `isSome` / `isOk`
等方法判定，不借助哨兵值或空指针。

## `Option<T>`

`Option` 用私有 ARC 载荷区分 `Some(null)` 与 `None`，因此 `T` 可以是任何类型，
包括引用类型、struct 和数组；判断不读取未初始化的槽位。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `some<T>(value)` | `Option<T>` | 构造有值分支，分配一个载荷；复制 `Option` 共享载荷 |
| `none<T>()` | `Option<T>` | 构造空分支，不分配 |
| `isSome()` / `isNone()` | `boolean` | 分支判定 |
| `unwrap()` | `T` | 空分支直接中止进程，不是可恢复错误 |
| `unwrapOr(fallback)` | `T` | 空分支返回预先求值的 `fallback` |
| `unwrapOrElse(fallback)` | `T` | 空分支调用 `func () -> T`，仅在需要时求值 |
| `map<U>(convert)` | `Option<U>` | 有值时转换，空值保持为空 |
| `andThen<U>(convert)` | `Option<U>` | 转换本身返回 `Option<U>`，用于串联可能缺失的步骤 |
| `filter(predicate)` | `Option<T>` | 谓词只在有值时调用；不通过则返回空分支 |

`some` 与 `none` 是显式类型实参的普通函数；上下文不能推导时写出
`some<i32>(value)`、`none<String>()`。

```text
from "std:alloc/option" import Option, some, none;
from "std:collections/vector" import Vector;

func firstPositive(values: Vector<i32>) -> Option<i32> {
    let index: usize = 0;
    while (index < values.length()) {
        let value = values.get(index).unwrap();
        if (value > 0) { return some<i32>(value); }
        index += 1;
    }
    return none<i32>();
}
```

`unwrap` 只是把缺失当编程错误的断言手段。外部输入、系统调用与用户数据应使用 `Result`，
或用 `unwrapOr` 给出明确的默认值。

## `Result<T, E>`

`Result` 保存两个互斥的 `Option` 字段，同一时刻只有一个有值；构造与解构都不会为无效分支
伪造泛型值。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `ok<T, E>(value)` / `err<T, E>(error)` | `Result<T, E>` | 构造成功或失败分支 |
| `isOk()` / `isErr()` | `boolean` | 分支判定 |
| `ok()` / `err()` | `Option<T>` / `Option<E>` | 读取对应分支，另一侧为空 |
| `unwrap()` / `unwrapErr()` | `T` / `E` | 在对侧分支调用时中止进程 |
| `unwrapOr(fallback)` | `T` | 失败时返回 `fallback` |
| `map<U>(convert)` | `Result<U, E>` | 只转换成功值，错误原样保留 |
| `mapErr<F>(convert)` | `Result<T, F>` | 只转换错误，成功值原样保留 |
| `andThen<U>(convert)` | `Result<U, E>` | 串联返回 `Result` 的步骤，首个错误短路 |

标准库的 I/O 模块统一返回 `Result<T, i32>`，错误码在平台边界映射；
`std:io/error` 给出常用常量的名字。`Result` 是可执行的原生错误通道，
调用方需要显式检查分支，错误路径因此留在源码中。

语言另有 `throw` / `try` / `catch` / `finally` 的非局部异常协议，适合无法就地处理的失败；
它当前只完成类型检查，原生后端尚未接通，见[异常与错误传播](../reference/exceptions.md)。
可恢复、需要调用方决策的错误用 `Result`，违反调用前提的编程错误用 `unwrap` 或运行时中止，
不要用异常代替普通业务分支。

```text
from "std:alloc/result" import Result, ok, err;
from "std:convert" import parseUnsigned;

func parsePort(text: string) -> Result<u16, i32> {
    let parsed = parseUnsigned(text, 10);
    if (parsed.isErr()) { return err<u16, i32>(22); }
    let value = parsed.unwrap();
    if (value == 0 or value > 65535) { return err<u16, i32>(22); }
    return ok<u16, i32>(value as u16);
}
```

示例中的 `22` 是无效参数错误码，与 `std:convert` 返回的偏移量属于不同错误类型：
解析偏移是 `usize` 字节位置，I/O 错误是平台错误码。需要同时保留两者时，
先转换再包装，不要直接互相复制数值。

## 选择建议

缺失是正常业务结果时用 `Option`，并用 `unwrapOr` 或模式判断给出缺省行为。
失败需要携带原因、需要调用方处理或需要区分多种错误时用 `Result`。
`unwrapOrElse` 与 `andThen` 都接受函数值，捕获外部状态的 lambda 支持情况
以[函数与回调](../reference/functions.md)为准。
