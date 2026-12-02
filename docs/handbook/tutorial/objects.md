# 教程三：值与共享状态

前面用 struct 返回统计结果。它适合表达一份独立快照。
当多个调用者需要观察同一份可变状态时，class 的引用语义更直接。
本章用同一业务概念比较这两种选择。

## 一份快照与一个对象

```text
struct Snapshot {
    pub accepted: i32;
}

class Meter {
    pub accepted: i32;

    pub func __init(self) {
        this.accepted = 0;
    }

    pub func record(self, value: i32) {
        if (value >= 0) { this.accepted += 1; }
    }

    pub func snapshot(self) -> Snapshot {
        return Snapshot{ accepted: this.accepted };
    }
}

func main() -> int {
    let meter = new Meter();
    let shared = meter;
    meter.record(3);
    let before = meter.snapshot();
    shared.record(5);
    let after = meter.snapshot();
    println(f"before={before.accepted}, after={after.accepted}");
    if (before.accepted == after.accepted) { return 1; }
    return 0;
}
```

`shared` 与 `meter` 指向同一个对象。通过任一引用调用 `record` 都改变同一份状态。
`before` 是 struct 值，后续记录不会回头改变它。代码中的差异来自类型语义，
并非变量名或“复制”这个日常用词决定。

## 生命周期由谁管理

`new Meter()` 创建托管对象，局部引用使对象保持存活。赋给 `shared` 增加共享关系，
离开作用域时各引用会依次清理；最后一个强引用消失才释放对象。
返回一个 class 值也不是把局部栈地址交给调用者，编译器需要处理所有权转移。

一个 struct 也可以包含 class 字段。此时复制 struct 会复制字段内容，
其中的引用仍共享托管对象；不能把“struct 是值”理解为递归复制整张对象图。

## 何时需要析构

对语言本身管理的普通字段，不必为了“释放对象”手写析构。
只有对象承担额外资源责任时，才需要明确的 `__destroy`。
析构发生在强引用归零时，而不是每次某个引用变量退出作用域时。

同样，ARC 不会识别并打破所有强引用环。双向对象关系通常需要把反向边设计成 `weak`，
使用前检查目标是否还存在。见[对象与内存](../language/memory.md)。

## 选择类型的提问顺序

1. 这是应该彼此独立的一份数据，还是需要共同观察的实体？
2. 哪个组件负责改变它，其他组件只读还是也可写？
3. 是否存在父子反向边或其他可能成环的结构？
4. 是否持有语言无法自动清理的外部资源？

先回答这些问题，再决定 class、struct 和 weak。
下一章用[泛型和 trait](abstraction.md)复用计算规则。
