# 控制流

## if、elif、else

条件必须是布尔值并放在圆括号中。每个分支的局部绑定只在所属作用域内有效。
从函数所有可达路径返回值时，分支结构还参与返回类型和缺失返回检查。

```text
func describe(value: i32) -> String {
    if (value < 0) { return "negative"; }
    elif (value == 0) { return "zero"; }
    else { return "positive"; }
}

func main() -> int {
    println(describe(1));
    return 0;
}
```

## while 与 C 风格 for

`while (condition)` 每轮先判断条件；条件表达式中的副作用也会每轮发生。
C 风格 `for` 按初始化、条件、循环体、step 的顺序运行，初始化段不写 `let`。

```text
func main() -> int {
    let visited: i32 = 0;
    for (index: i32 = 0; index < 4; index++) {
        if (index == 1) { continue; }
        visited += 1;
    }
    println(f"visited={visited}");
    return 0;
}
```

`continue` 跳过本轮剩余体，但仍执行 C 风格循环的 step；
`break` 跳出循环，`return` 离开函数，两者都不再执行该循环的 step。
这些出口还会触发相应作用域清理，不能为了优化把清理固定放在正常尾部。

## for-in

内建数组可以使用 `for (value in values)` 遍历，循环变量代表当轮元素。
不要假定对循环变量赋值就能修改原数组，修改集合内容应使用已明确支持的索引或指针路径。
前端还定义 `iter()` / `hasNext()` / `next()` 协议；某个协议实现能静态检查通过，
仍需验证其具体类型能进入 HIR 和原生代码。

## match

```text
func main() -> int {
    let value: i32 = 2;
    let name = match value {
        case 1 => "one"
        case 2 => "two"
        default => "other"
    };
    println(name);
    return 0;
}
```

被匹配值只计算一次；case 按源码顺序处理，未命中才继续下一个。
值 match 的各分支要形成可统一的结果类型，当前原生路径应提供 `default`。
类型模式还受类型关系与静态可达性检查约束。

## return 与清理

返回表达式先得到结果，再完成当前路径所需的生命周期处理。
返回托管对象不是“先销毁局部再把悬空指针交出去”，编译器必须保留或转移必要所有权。
同理，循环中遇到 `continue` 或 `break` 不能跳过该层应有的析构。

## 尚未形成原生承诺的控制流

`try`、`catch`、`finally`、`throw` 与 `yield` 有前端表示，但异常展开和挂起还不能用普通循环
的实现结果来推断。`with` 当前是作用域绑定，不自动增加资源进入/退出钩子。
异常的类型规则、`catch` 匹配顺序与 `finally` 覆盖规则见
[异常与错误传播](exceptions.md)；使用这些关键字前先核对
[实现边界](../compiler/status.md)。
