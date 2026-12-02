# 对象与内存

## 值与引用

`struct` 表示值，赋值复制内容；`class` 表示引用，赋值共享对象。
托管对象使用自动引用计数（ARC），强引用归零时调用析构并释放对象。
包含托管字段的聚合复制与退出作用域也需要维护这些字段的所有权。

```text
struct Point {
    pub x: i32;
    pub y: i32;
}

class Counter {
    pub value: i32;
    pub func __init(self, value: i32) {
        this.value = value;
    }
    pub func increment(self) {
        this.value += 1;
    }
}

func main() -> int {
    let original = Point{ x: 1, y: 2 };
    let copy = original;
    copy.x = 9;
    let counter = new Counter(1);
    let shared = counter;
    shared.increment();
    return original.x + counter.value - 3;
}
```

`struct` 用字段初始化；`class` 用 `new` 调用 `__init`。
方法声明中的 `self` 表示接收者，体内通过 `this` 访问实例。
子类构造器不自动继承，应显式声明自己的初始化过程。

## weak 与析构

```text
class Node {
    pub value: i32;
    pub weak parent: Node;
    pub func __init(self, value: i32) {
        this.value = value;
    }
}
```

`weak` 字段不保活对象，适合父子关系中的反向引用；目标销毁后读取会得到空值，
使用前必须处理该情况。ARC 不会自动回收强引用环，应通过所有权结构或弱引用避免环。

自定义清理写在 `pub func __destroy(self)` 中。生命周期并不只发生在块末尾：
覆盖赋值、参数传递、返回转移、循环退出和聚合字段析构都需要遵守引用语义。
仓库的 `examples/arc-weak.nov` 对这些路径提供可观察的输出用例。

## 原始指针

```text
func main() -> int {
    let value: i32 = 7;
    let pointer: i32* = &value;
    unsafe {
        *pointer = 9;
    }
    return value - 9;
}
```

取址本身是安全操作；穿指针读写、指针下标以及不安全调用需要 `unsafe`。
指针可判空，但判空不证明其指向的存储仍有效，也不证明访问范围合法。

## 不安全函数

`unsafe func` 把安全前提交给调用方，`extern func` 同样要求不安全上下文。
声明函数为不安全并不会自动使整个函数体进入不安全上下文，体内原始内存操作仍应显式包块。
经函数值或重导出调用时，安全约束也不能丢失。

!!! warning "with 的当前含义"
    当前 HIR 将 `with` 作为带作用域的绑定降级，不自动补 `__enter` / `__exit` 资源钩子。
    不要依据旧设计示例假定它等价于已实现的资源管理协议。
