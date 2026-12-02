# 从熟悉的语法迁移

这页是一份写 Novella 时的检查表。
熟悉其他语言可以帮助阅读，但外观相似的语法不保证相同的类型、所有权或运行时语义。

## 函数和控制流

函数声明写 `func`，返回类型通常写 `->`。
`if`、`while` 和 `for` 条件带圆括号，分支关键字为 `elif`。
C 风格 `for` 初始化段不写 `let`；自增只有后缀形式。
语句需要分号，换行不自动补分号。

```text
func main() -> int {
    let total: i32 = 0;
    for (index: i32 = 0; index < 3; index++) {
        total += index;
    }
    println(f"total={total}");
    return 0;
}
```

## 变量与数字

`let` 可赋值，`const` 绑定不能再次赋值。
`int` 是 `i32`，不要把它自动当成机器字宽或任意精度整数。
赋值中的无损扩宽与二元运算的类型匹配是不同规则。
需要窄化、跨符号或其他显式转换时写 `as`，并审查取值范围。

## 对象与构造

`class` 用 `new Type(...)`，`struct` 用 `Type{ field: value }`。
class 赋值共享对象，struct 复制字段内容；包含 class 字段的 struct 并不递归深拷贝对象图。
方法声明使用 `self`，体内通过 `this` 访问实例。
子类需要自己的构造器，不能假定父类构造器自动继承。

Novella 以 ARC 管理托管对象。不要把它当作 tracing GC，也不要自行释放仍被强引用的对象。
原始指针操作仍需显式 unsafe，ARC 不会替任意裸指针证明有效性。

## 字符串和容器

单引号同样表示字符串，`String` 内部为 UTF-16。
`length()`、`charCount()`、`byteLength()` 对应不同单位；
数组没有一个可以从其他语言照搬的通用 `.length` 属性。
当前不要假定存在成熟的 `List`、`Map`、文件或网络模块。

## 异常、异步与资源块

不要只因看到 `try`、`await`、`yield` 就据此安排原生执行架构。
这些关键字的前端表示与后端执行模型尚有差距。
`with` 目前不自动调用资源进入/退出钩子，不能照抄上下文管理代码后认为清理已保证。

## 导入

模块用 `from "helper" import name;` 或命名空间导入。
本地路径不写点路径段；标准库用 `std:`，父目录用 `super:`，项目根用 `@:`。
类型和 unsafe 标记随导入保留，不因换一个本地名字就改变语义。

遇到差异先查[语言参考](../reference/lexical.md)，再用 `check`、HIR 导出与原生运行分层验证。
