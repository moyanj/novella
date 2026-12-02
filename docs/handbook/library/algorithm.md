# `std:core/algorithm`：泛型区间算法

这个 core 层模块提供无分配的泛型遍历。
当前数组形参不携带长度，因此所有接口接收 `items: T[]` 与 `length: usize`，
并声明为 unsafe。调用方保证范围在执行期间有效，回调遵守对应签名。

## 接口索引

| 接口 | 回调 | 返回值 | 空区间 |
| --- | --- | --- | --- |
| `all<T>` | `func (T) -> boolean` | `boolean` | `true` |
| `any<T>` | `func (T) -> boolean` | `boolean` | `false` |
| `findIndex<T>` | `func (T) -> boolean` | `isize` | `-1` |
| `count<T>` | `func (T) -> boolean` | `usize` | 零 |
| `fold<T, U>` | `func (U, T) -> U` | `U` | 返回传入 initial |
| `forEach<T>` | `func (T) -> void` | 无结果 | 不调用回调 |

回调按下标顺序执行。`all`、`any` 和 `findIndex` 在结果确定后立即短路，
不能依赖它们为每个元素执行副作用。`findIndex` 返回带符号类型，以负值表示未命中，
转换成 `usize` 前必须先判定是否找到。

## fold 示例

```text
from "std:core/algorithm" import fold, count;

func add(total: i32, value: i32) -> i32 { return total + value; }
func positive(value: i32) -> boolean { return value > 0; }

func main() -> int {
    let values: i32[3] = [1, -2, 3];
    unsafe {
        let total = fold<i32, i32>(values, 3, 0, add);
        let accepted = count<i32>(values, 3, positive);
        println(f"total={total}, positive={accepted}");
    }
    return 0;
}
```

`fold` 中 `U` 是累加器类型，`T` 是元素类型，两者不必相同。
每次调用把当前累加器与当轮元素交给回调，再保存结果。
泛型实例化在使用点确定具体类型，不需要运行时类型判断。

## 安全前提

调用者负责保证前 `length` 个元素可读，并在执行期间保持存储有效。
回调若修改原始区间或释放其关联存储，会破坏后续迭代前提。
当回调涉及托管对象或不安全外部调用时，还应审查其生命周期与函数类型安全标记。

空区间不读取元素，也不调用回调，可以使用空指针表示；
但这不意味着普通安全数组接口已经能够自动携带并验证长度。
本模块不能替代一个具备容量、长度与所有权不变量的动态容器。

## 与手写循环的选择

短路谓词、计数和折叠适合用对应接口表达意图。
若需要多个独立结果且每项读取成本高，可考虑一个明确的单次循环，而不是无条件多次遍历。
不要为了套用算法把本来清楚的控制流拆成带隐含副作用的回调。

对于捕获局部状态的 lambda，先确认原生链路支持；
当前可靠示例使用具名函数或无捕获 lambda。
