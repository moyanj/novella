# 教程四：从重复代码到抽象

抽象应该消除真实的重复。本章先复用一个值变换，再用 trait 表达计算能力，
最后解释什么时候才需要动态派发。

## 用函数值复用流程

```text
func twice<T>(value: T, transform: func (T) -> T) -> T {
    return transform(transform(value));
}

func increment(value: i32) -> i32 {
    return value + 1;
}

func main() -> int {
    let result = twice<i32>(1, increment);
    println(f"result={result}");
    return 0;
}
```

`twice` 不知道 `T` 是什么，也不对它做整数运算；它只依赖一个符合签名的变换函数。
传入 `i32` 后，编译器为具体类型生成实例。这里不需要把所有值装箱成一个“通用对象”。

函数值的签名就是契约。若一个函数返回 `i64`，它不能直接充当 `func (i32) -> i32`。
若回调是不安全函数，调用处也必须遵守不安全函数类型的约束。

## 用 trait 表达能力

```text
trait Measure {
    func amount(self) -> i32;
}

struct Reading(Measure) {
    pub value: i32;
    pub func amount(self) -> i32 { return this.value; }
}

func doubled<T: Measure>(value: T) -> i32 {
    return value.amount() * 2;
}

func main() -> int {
    let reading = Reading{ value: 6 };
    println(f"amount={doubled(reading)}");
    return 0;
}
```

`T: Measure` 表示调用者提供的类型必须满足这个能力。编译器根据具体实现选择方法，
适合编译时已知接收者类型的流程。trait 的存在不意味着每次调用都走虚表。

## 把类型选择推迟到运行时

当一个值必须在运行时容纳多个实现类型时，可使用拥有型 `dyn Measure`。
这改变了表示：值需要保留载荷与派发信息，struct 可能装箱，引用生命周期需要 ARC。
因此不应为“以后也许扩展”而把所有泛型接口都改成 dyn。

关联类型描述由实现决定的类型，例如 `Read.Item`；泛型参数则描述一次实例化的输入选择。
当 dyn 的方法需要某个关联类型时，应把绑定写完整，例如 `dyn Read<Item = i32>`。

## 接下来怎么读

- 查语法和规则：[函数](../reference/functions.md)、[泛型与 trait](../language/generics.md)。
- 查标准库如何使用泛型：[区间算法](../library/algorithm.md)。
- 查真正能生成的代码：[实现边界](../compiler/status.md)。

这组教程覆盖了一个从具体逻辑到模块、对象和抽象的阅读顺序。
后面的参考章节按主题组织，适合写代码时定位规则。
