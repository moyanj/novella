# 异常与错误传播

语言有两种错误通道：`Result` 是可在原生构建中执行的显式返回值，
`throw` / `try` / `catch` / `finally` 是语言级的非局部传播协议。
两者不能互相替代：可恢复、需要调用方逐处决策的错误用 `Result`；
无法在当前位置处理、需要跳过整段调用链的失败才用异常。

异常的类型规则与流分析已经落地，原生后端尚未实现展开。
`novella check` 会接受本节代码，`novella compile` 会在 `throw` / `try` 处报
`HIR 降级失败：暂不支持降级语法节点`。是否可运行以[实现边界](../compiler/status.md)为准。

## 错误对象

`std:exception` 不是标准库目录中的文件，而是编译器提供的内建静态名义根：

```text
from "std:exception" import Exception;

class ZeroDivisionError(Exception) {
    pub message: String;
    pub func __init(self, message: String) { this.message = message; }
}

class DomainError(ZeroDivisionError) {
    pub func __init(self) { this.message = String.fromLiteral("domain"); }
}
```

`Exception` 当前只有静态名义身份，运行时表示尚未实现；根构造器不接受实参。
用户异常是普通 `class`：用 `__init` 携带字段，可继续派生子类。
不导入 `std:exception` 时 `Exception` 未定义，不能作为基类。

## `throw`

```text
func divide(a: i64, b: i64) -> i64 {
    if (b == 0) { throw new ZeroDivisionError(String.fromLiteral("division by zero")); }
    return a / b;
}
```

| 规则 | 说明 |
| --- | --- |
| 操作数类型 | 必须是 `Exception` 或子类的 class 引用；struct、标量与未导入的名字都拒绝 |
| 所有权 | 设计语义为抛出时保留一次引用，随传播路径持有，catch 消费后释放 |
| `throw;` | 只在 `catch` 块内合法，重抛当前异常；在其他位置报错 |

## `try` / `catch` / `finally`

```text
func demo() -> int {
    try {
        return 1;
    } catch (error: ZeroDivisionError) {
        return 2;
    } catch (other: Exception) {
        return 3;
    } finally {
        println("cleanup");
    }
}
```

- `try` 之后必须至少有一个 `catch` 或 `finally`；`try { }` 单独出现是语法错误。
- catch 按声明顺序匹配，第一个类型相符（含子类）的生效。
- 省略注解的 `catch (e)` 等价 `catch (e: Exception)`，捕获一切。
- catch 类型必须是 `Exception` 子类；用无关 class 作为 catch 类型会报错。
- 父类 catch 写在子类 catch 之前会覆盖后者，编译器直接拒绝该子类 catch。
- 没有被匹配的异常继续向上传播；越过 `main` 的终止语义由 codegen 定义，当前尚未实现。

`finally` 在正常结束、`return`、`throw`、`break`、`continue` 离开 try 时都会执行；
`finally` 内的 `return` 或 `throw` 覆盖外层控制流。流分析把 `try` 内的函数调用、
`new` 与 `await` 视为可能抛出的出口：局部变量若在 `try` 中赋值、又在 `try` 外读取，
`catch` 分支也必须完成赋值，否则报“局部变量可能尚未初始化”。纯赋值本身不产生异常出口。

## 与 `Result` 的分工

| 场景 | 选择 |
| --- | --- |
| 文件不存在、解析失败、网络超时 | `Result<T, i32>` 或专用错误类型 |
| 参数违反调用前提、内部不变量破坏 | `unwrap()` / 运行时中止 |
| 跨多层调用放弃当前操作 | `throw`（待原生后端支持） |

标准库的 I/O 全部返回 `Result`，不抛异常；这样调用点无需 `try`，
错误码也可与 `std:io/error` 常量直接比较。异常更适合在未来作为框架级
不可恢复错误的通道，而不是普通业务分支。

`async` 与 `with` 的资源钩子同样只完成静态协议，边界见
[控制流](control-flow.md)与[实现边界](../compiler/status.md)。
