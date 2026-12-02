# 数组与元组

数组把同类型元素放在一个定长值中，元组把不同类型的值组合起来。
两者都可能包含托管引用，因此值复制不意味着编译器可以忽略内部字段的 ARC 操作。

## 定长数组

```text
func main() -> int {
    let readings: i32[4] = [3, -2, 4, 5];
    let total: i32 = 0;
    for (reading in readings) {
        total += reading;
    }
    println(f"total={total}");
    return 0;
}
```

`i32[4]` 同时规定元素类型和数量。数组字面量的元素必须与目标类型兼容，
初始化数量也必须与定长类型一致。可以省略整个注解让编译器推导，
但不能用局部声明 `let readings: i32[] = ...` 表示自动推断长度；当前编译器会拒绝。

`for-in` 适合在保留数组长度的本地上下文遍历。
不要把其他语言的动态数组、自动扩容或切片视图接口直接套到这里；
需要可增长序列时使用 [`std:collections/vector`](../library/collections.md)。

## 数组形参与长度

```text
unsafe func sum(values: i32[], length: usize) -> i32 {
    let total: i32 = 0;
    let index: usize = 0;
    unsafe {
        while (index < length) {
            total += values[index];
            index += 1;
        }
    }
    return total;
}

func main() -> int {
    let values: i32[3] = [2, 3, 4];
    unsafe {
        println(f"sum={sum(values, 3)}");
    }
    return 0;
}
```

形参 `T[]` 按指针形式传递，不自动携带元素数量。
函数不能通过这个类型证明传入长度正确，因此上例将范围前提标为不安全调用契约。
调用者必须保证对应元素在整个调用期间有效且可读。

这里的长度以元素计数；[`std:core/mem`](../library/mem.md) 则以字节计数。
把元素数量直接用作字节复制长度，会在元素宽度不为一个字节时产生错误。

## 元组与解构

```text
func sample() -> (i32, boolean) {
    return (7, true);
}

func main() -> int {
    let (value, valid) = sample();
    if (valid) { println(f"value={value}"); }
    return 0;
}
```

元组的位置与类型都是结果的一部分。解构绑定的数量应与元组形状一致，
每个绑定获得对应位置的类型。需要公开一个拥有稳定字段含义的结果时，
具名 struct 通常比不断增加元组位置更易读；参见[模块教程](../tutorial/modules.md)。

## 复制与生命周期

数组或元组中的 struct 按值复制，class 字段复制引用并维护引用计数。
若复制后修改某个共享 class 对象，两份聚合都可能观察到对象变化。
“聚合是值”与“聚合中的每个对象都深拷贝”是不同的规则。

析构顺序与次数可以用仓库的 `examples/array-arc.nov` 复验。
离开局部作用域、覆盖聚合和从函数返回都属于需要检查的生命周期路径。
