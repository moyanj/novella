# 函数、方法与函数值

## 函数签名

```text
func add(left: i32, right: i32) -> i32 {
    return left + right;
}
```

签名描述参数顺序、参数类型与结果类型。返回注解也可写 `: i32`。
普通有体函数省略返回注解时可按可达返回推导；递归依赖构成推导环时，应补显式注解。
外部声明的参数必须有明确类型，因为编译器无法从不存在的函数体建立 ABI。

公开接口建议保留显式注解：调用者无需阅读函数体就能理解输入、结果与所有权关系。
不要用返回推导隐藏接口的类型变化。

## 参数与调用

传参遵守赋值兼容规则，允许的同符号无损扩宽不会自动把任意回调签名也改成兼容。
class 参数共享对象，struct 参数传递值内容；需要修改调用者存储时必须使用合适的
接收者或显式指针设计，不能只修改一个普通值参数后期待外部同步变化。

默认实参在声明所属模块环境展开，并按参数顺序处理；可引用此前参数的快照。
不要把默认表达式理解为从调用者模块随意捕获同名变量。
有副作用的默认值应特别谨慎，明确每次调用是否执行以及执行顺序。

## 方法

```text
struct Point {
    pub x: i32;
    pub func shift(self, amount: i32) {
        this.x += amount;
    }
}

func main() -> int {
    let point = Point{ x: 2 };
    point.shift(3);
    println(f"x={point.x}");
    return 0;
}
```

`self` 在声明中标记接收者，调用者写 `point.shift(3)`，不重复传入接收者。
体内用 `this`。struct 方法的接收者按可修改原实例的存储路径降级，
因此本例改变 `point.x`；这与把 struct 作为普通值参数传入不同。

静态方法写 `static func`，通过类型名访问，不依赖实例接收者。
`String.fromInteger` 是标准库中的实际例子。

## 函数值与 lambda

```text
type Transform = func (i32) -> i32;

func apply(value: i32, transform: Transform) -> i32 {
    return transform(value);
}

func main() -> int {
    let transform: Transform = (value: i32) => value + 1;
    println(f"result={apply(4, transform)}");
    return 0;
}
```

无捕获 lambda 可降级为独立函数实体。捕获局部环境需要额外闭包表示，
不能由上例推断已经实现。传给 C 的回调还有 ABI 与生命周期要求，见[不安全与 FFI](unsafe.md)。

## 安全性也是签名的一部分

`unsafe func (i32) -> i32` 保留调用方需要建立的安全前提。
安全函数可用于要求不安全调用的回调位置；反向转换会丢失契约，应被拒绝。
`unsafe func` 的函数体不会因此自动免除显式 `unsafe` 块。

异步函数、await 与协作调度属于另外的执行模型；当前不把它们作为已接通的原生函数能力。
