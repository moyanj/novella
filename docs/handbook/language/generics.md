# 泛型与 trait

当前原生链路已接通泛型单态化、静态 trait 调用和拥有型 `dyn`。
实例化后的 HIR 使用具体类型，未定型的泛型形参不能直接进入后端。

## 泛型函数与类型

```text
struct Box<T> {
    pub value: T;
}

func identity<T>(value: T) -> T {
    return value;
}

func main() -> int {
    let boxed = Box<i32>{ value: identity<i32>(42) };
    return boxed.value - 42;
}
```

编译器按声明身份与具体类型实参区分实例，未使用的模板不发射。
递归调用可复用已登记实例；不断生成新类型的递归实例化会受到工程上限约束。
仓库的 `examples/generics.nov` 还展示泛型方法、继承与跨层嵌套。

## trait 与关联类型

```text
trait Read {
    type Item;
    func read(self) -> Self.Item;
}

struct Number(Read) {
    type Read.Item = i32;
    pub item: i32;
    pub func read(self) -> i32 {
        return this.item;
    }
}

func main() -> int {
    let number = Number{ item: 42 };
    return number.read() - 42;
}
```

类型在声明中列出所实现的 trait，并在类型体内绑定关联类型。
静态约束调用根据已验证实现选择具体方法，不需要运行时见证参数。

## 拥有型 dyn

```text
trait Read {
    type Item;
    func read(self) -> Self.Item;
}

struct Number(Read) {
    type Read.Item = i32;
    pub item: i32;
    pub func read(self) -> i32 { return this.item; }
}

func main() -> int {
    let value: dyn Read<Item = i32> = Number{ item: 42 };
    let shared = value;
    return shared.read() - 42;
}
```

`dyn` 保存载荷及派发所需的见证信息。struct 转为拥有型 `dyn` 时装箱复制；
class 载荷持有对象引用。复制 `dyn` 共享载荷，析构遵守 ARC。
这里的 `dyn` 是拥有型值，不代表已存在一套借用型 trait object 接口。

完整动态派发、默认方法与 class 转换示例见仓库 `examples/dyn-traits.nov`。
需要确认新组合时，同时执行 `check`、导出 HIR 并运行原生程序，见[实现边界](../compiler/status.md)。
