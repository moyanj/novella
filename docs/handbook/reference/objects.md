# 聚合、可见性与继承

## struct：具名值

struct 的字段组成值布局，使用 `Type{ field: value }` 初始化。
它适合坐标、统计快照、协议记录等独立数据。struct 不通过 `new` 调用 class 构造器。

```text
struct Position {
    pub line: i32;
    pub column: i32;
}

func main() -> int {
    let first = Position{ line: 1, column: 2 };
    let second = first;
    second.column = 9;
    if (first.column == second.column) { return 1; }
    return 0;
}
```

字段初始化表达式按源码顺序求值，缺省字段按声明顺序在定义模块环境求值。
有副作用的字段默认值不能被当作只在声明时运行一次的全局初始化。

## class：共享实体

class 使用堆对象与 ARC。`new` 选择自身的 `__init`，普通变量赋值共享引用。
`__destroy` 用于强引用归零时的自定义清理，不能把它当作随意多次调用的普通释放函数。
对象中的强字段与弱字段具有不同保活效果。

## 可见性

`pub` 表达面向导入者的公开声明，`pri` 表达私有实现意图。
一个类型公开，不代表它的每个字段或方法都公开。
跨模块 API 应分别审查类型能否命名、成员能否访问、调用能否保持安全契约。

标准库 `String.data` 是私有字段，外部通过检查过的接口读取码元，
而不是把内部 UTF-16 缓冲区当成稳定的公开布局。
访问控制不代替内存安全，公开的 unsafe 方法仍要求调用者满足契约。

## class 继承

```text
class Base {
    pub value: i32;
    pub func __init(self, value: i32) { this.value = value; }
}

class Tagged(Base) {
    pub tag: i32;
    pub func __init(self, value: i32, tag: i32) {
        this.value = value;
        this.tag = tag;
    }
}

func main() -> int {
    let item = new Tagged(7, 2);
    println(f"value={item.value}, tag={item.tag}");
    return 0;
}
```

class 采用单继承；构造器不自动继承，子类应明确初始化其负责的状态。
继承字段布局由编译器沿父链统一展开，不能在模块外按想象的偏移访问对象。
方法覆写与 trait 默认方法选择应遵守当前语义检查，不能直接套用其他语言的关键字。

## 组合还是继承

只有确实存在替代关系与共同对象语义时再使用继承。
只需要复用数据或能力时，可用字段组合与 trait；需要独立数据快照时，优先考虑 struct。
`dyn` 是能力擦除与动态派发机制，不等于把任意 class 自动转换成通用基类。

内存细节见[对象与内存](../language/memory.md)，抽象细节见[泛型与 trait](../language/generics.md)。
