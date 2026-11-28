# 标准库

标准库优先用 Novella 实现算法，只在托管运行时和宿主系统边界声明 `extern`。
`String` 是 UTF-16 class；默认环境 `site` 提供 `String`、其导入别名 `string`、
`print` 和 `println`，用户本地声明优先于默认环境。这些名字也可从 `std:site` 显式导入或重导出。
标准库身份由配置的 std 根目录及类型声明确定；同名用户 class 不触发字符串特殊降级。
`docs/stdlib-design.md` 中尚未落地的模块和接口仍是设计草案，以本文件及源码为准。

## 分层与外部边界

`modules.toml` 声明每个模块的层级，编译器据此判断 `@no_std`（以及更强、只允许 core 层的
`@no_alloc`）环境可导入哪些模块：

| 模块 | 层级 | 说明 |
| --- | --- | --- |
| `std:math` | core | 整数工具跨目标可用；f64 函数与常量按浮点能力条件编译 |
| `std:mem` | core | 纯 Novella 字节复制、移动、填充和比较，无分配 |
| `std:bits` | core | 纯 Novella 整数位运算工具 |
| `std:algorithm` | core | 无分配泛型区间算法，使用单态化和函数回调 |
| `std:ffi` | alloc | 全部外部声明的唯一入口，平台服务使用条件编译 |
| `std:string` | alloc | UTF-16 `String`，含纯 Novella 数值格式化 |
| `std:io` | std | UTF-8 标准输出，系统边界为宿主 `write` |
| `std:site` | std | 公开重导出默认环境中的字符串与输出接口 |

core 不使用堆，也不调用 OS 服务；alloc 需要托管运行时；std 需要宿主 libc / OS。
未在清单中声明的模块按 std 处理。标准库源码仅保留四个外部入口，全部集中在 `std:ffi`：
`novella_rt_malloc`、`novella_rt_free`、`novella_rt_abort` 和 `write`。
前三者由通用 runtime 提供；`write` 使用 `@cfg(target_os = "linux")`，裸机不声明宿主输出符号。
字符串与输出模块按需导入，不再各自重复声明。声明的存在本身不会产生链接依赖。

`std:mem` 源码不声明或显式调用 libc 的 `mem*`。LLVM 优化仍可能把字节循环转成隐式内存 helper，
因此裸机 support 归档继续保留；这与托管 runtime 的分配和 ARC 依赖无关。

## 不安全接口与跨平台约束

`unsafe func` 声明调用方必须证明的安全契约；直接调用或经 `unsafe func (...) -> T` 函数值调用，
都必须处于显式 `unsafe { ... }` 块中。函数体不会自动进入不安全上下文，仍需为原始内存访问写出
`unsafe` 块。`extern` 隐含同样的调用约束，不能经函数值或重导出转换成安全函数；
同签名的安全函数可以作为不安全回调使用，反向转换被拒绝。

`std:mem`、`std:algorithm`、`String.unitAt` 与 `String.writeUtf8` 是不安全接口；
`String.codeUnitAt`、字符串下标和 `print` / `println` 提供有检查或自行建立前提的安全入口。
所有区间长度和下标使用 `usize`；内存移动不依赖指针宽度、指针转整数或跨对象地址排序。
浮点接口与私有实现沿用 `@cfg(target_has_float)` 裁剪，平台外部声明沿用目标条件编译。
当前原生目标仍为 `x86_64-unknown-linux-gnu` 和 `x86_64-unknown-none-elf`；不代表新增其他 OS 后端。

## `std:mem`

- `copy(dst, src, len)` 逐字节复制；源和目标不得部分重叠，允许完全相同。
- `move(dst, src, len)` 允许任意重叠及原地移动；通过元素地址相等判断是否需要倒序复制，
  时间为 O(len)、额外空间为 O(1)，不分配临时缓冲区。
- `fill(dst, value, len)` 用一个 `u8` 值填充区间。
- `compare(a, b, len)` 按无符号字节字典序返回 `-1`、`0` 或 `1`。

四个函数均声明为 `pub unsafe func`。调用方须保证源区间可读、目标区间可写且满足上述重叠规则。
零长度不访问内存，因此允许传入空指针；这些接口不提供越界检查，也不把原始指针变成安全切片。

## `std:algorithm`

`all`、`any`、`findIndex`、`count`、`fold`、`forEach` 用泛型函数实现，在使用点按实际类型单态化，
不引入堆分配或动态派发。回调可以是匹配签名的函数或语言当前支持的 lambda。

当前 `T[]` 形参会退化为指针，不携带长度，所以每个接口都显式接收 `length: usize`。
六个函数均声明为 `pub unsafe func`；调用方须保证执行期间前 `length` 个元素可读。
空区间允许空指针且不调用回调。
回调按下标顺序执行；`all`、`any`、`findIndex` 在结果确定后立即短路。

| 接口 | 回调 | 空区间结果 |
| --- | --- | --- |
| `all<T>(items, length, predicate)` | `func (T) -> boolean` | `true` |
| `any<T>(items, length, predicate)` | `func (T) -> boolean` | `false` |
| `findIndex<T>(items, length, predicate)` | `func (T) -> boolean` | `-1` |
| `count<T>(items, length, predicate)` | `func (T) -> boolean` | `0` |
| `fold<T, U>(items, length, initial, combine)` | `func (U, T) -> U` | `initial` |
| `forEach<T>(items, length, action)` | `func (T) -> void` | 无操作 |

`findIndex` 返回首个匹配项的零起始 `isize` 下标，未匹配返回 `-1`；传入长度不得超过 `isize` 最大值。
`fold` 从左向右归约，允许元素类型与累积值类型不同，例如把 `i32` 累加到 `i64`：

```novella
@no_alloc;
from "std:algorithm" import all, fold;

func positive(value: i32) -> boolean { return value > 0; }
func add(total: i64, value: i32) -> i64 { return total + value; }

func main() -> int {
    let values: i32[4] = [1, 2, 3, 4];
    unsafe {
        if (!all(values, 4, positive)) { return 1; }
        if (fold(values, 4, 0 as i64, add) != 10) { return 2; }
    }
    return 0;
}
```

## `std:math`

`abs(i64) -> u64` 覆盖 `i64` 最小值，`min` / `max` 接收 `i64`；三者在无浮点裸机目标上同样可用。
`PI`、`E` 是 f64 常量，与全部浮点公开函数和私有 helper 一起由 `@cfg(target_has_float)` 裁剪，
无需因为导入整数工具而要求整个目标具备浮点。浮点函数均由 Novella 实现，不调用 libm：

- `fabs` 清除符号位，`±0` 均得到 `+0`，NaN 的载荷位保持不变。
- `trunc` 按指数清除小数位，避免浮点转整数导致大值、NaN 或无穷出错。
- `ceil` / `floor` 分别向正 / 负无穷取整；`round` 向最近整数舍入，半值远离零。
  这些函数保留负零，并允许 NaN、无穷和超出 `i64` 范围的有限数。
- `sqrt` 保留 `±0`、NaN 和正无穷，负数返回 NaN；次正规数先精确缩放，
  再以位模式初值进行六次 Newton 迭代，最后还原尺度。
  原生回归对有限正数使用 2 ULP 容差，**不承诺所有输入都正确舍入**。

这些函数不提供宿主浮点异常标志或动态舍入模式的兼容契约。

## `std:io`

```novella
from "std:io" import print, println;

func main() -> int {
    println("hello, 世界 🎉");
    return 0;
}
```

- `print(message)` 写出全部字节；`println(message)` 再追加一个 LF，空串只输出换行。
  两者直接调用 `write`，不经过 libc 的 `FILE` 缓冲，无需 flush。
- 编码走 `String.writeUtf8`：逐个 UTF-16 码元编码为 UTF-8，代理对合成为一个四字节序列，
  **孤立代理码元替换为 U+FFFD**，因此中文与 emoji 都按 UTF-8 输出。
- `null` 实参不写任何字节，也不追加换行。
- 缓冲区用 runtime 分配器，上界为 `length() * 3 + 4` 字节；乘加前检查长度溢出。
  短写会继续写剩余字节；分配失败、写错误或零进展会终止程序，避免静默丢失尾部或无限循环。
- 系统边界为宿主 `write` 与 runtime 的分配、释放和终止入口；裸机目标不提供本模块。

## `std:string`

- `length()` 返回 UTF-16 码元数，`byteLength()` 返回缓冲区字节数。
- `codeUnitAt(index)` 与只读下标 `value[index]` 返回 `u16`；越界终止。
- `charCount()` 将有效代理对计为一个字符，孤立代理码元计为一个。
- `slice(start, length)` 按码元索引，允许切开代理对，复制数据并返回新 `String`。
  `slice(length(), 0)` 合法；无效范围终止。
- `equals`、`compare`、`concat` 用 Novella 源码实现；比较按 UTF-16 码元顺序。
  `+`、`+=` 调用 `concat`，`==`/`!=` 比较内容；与 `null` 比较保留引用判空语义。
- 缓冲区使用 runtime 分配器；越界、分配失败或长度溢出调用 runtime 的终止入口。
  `concat` 在加法与乘法前检查长度上界，`slice` 从已校验的原串长度推得分配上界。
- `fromInteger` / `fromUnsigned` / `fromBoolean` 提供十进制或 `true`/`false` 文本，
  整数转换涵盖 `i64` 最小值与 `u64` 最大值。
- `fromFloat32` / `fromFloat64` 在支持浮点的目标上分别采用 9 / 17 位有效数字的 `%g` 规则，
  覆盖负零、正负无穷与带符号 NaN；由 IEEE 位模式和固定大小的栈上十进制大整数精确展开，
  再按最近偶数舍入、去尾零并选择定点或科学计数法。临时工作区不分配堆内存，结果仍为正常的 ARC `String`。
  输出固定使用 ASCII 小数点和最近偶数舍入，不依赖进程 locale、浮点舍入模式或 `strfromd`。
  该实现优先保证输出契约，不是最短字符串或高速 Ryu 算法。
- `unsafe func unitAt(index)` 按 `u16` 读码元，不做越界校验，调用方保证 `index < length()`。
- `unsafe func writeUtf8(out)` 把全部码元按 UTF-8 写入 `out`，返回字节数，语义与 `std:io` 的编码一致；
  调用方须提供可写且不与原串存储重叠的 `length() * 3 + 4` 字节空间。私有 `encodeUtf8` 承担实体。

普通 / raw 字面量在 HIR 中显式降级为 String 构造指令；LLVM 发射通过 runtime 对象分配器
创建带析构回调的 String，并通过 runtime 缓冲区分配接口分配 UTF-16 存储。
f-string 的插值按源码顺序各求值一次，接受 String、整数、boolean、f32/f64，以及提供
`__str(self) -> String` 的 class/struct。裸整数插值按 i64/u64 定型，裸浮点插值按 f64 定型；
f16 和其他无转换契约的值明确报错。文本里的 `{{` / `}}` 表示字面花括号。
字节串 `b"..."` 降级为内联定长数组 `u8[N]`，不依赖 String 或 ARC。可运行示例见
`examples/string-literal.nov`、`examples/string-ops.nov` 和 `examples/string-format.nov`。

通用对象 runtime 提供分配、原子引用计数、weak 控制块和析构回调，见
[runtime 说明](../crates/novella-runtime/README.md)。class 局部由自动 ARC 管理；
构造时先分配零初始化对象，再按父到子声明顺序计算字段初值，最后调用 `__init`，
默认构造参数在定义模块环境展开。析构接收者不能再创建或捕获自身强引用；
仅允许直接访问自身字段，字段对象的方法仍可调用。自身实例方法的调用或提取会报错，
因为当前没有借用效果分析来证明这些方法不会通过返回、传参或赋值间接复活自身。

## 公共入口与重导出

`site` 使用 `pub from` 转发真实定义，并以 `pub from "string" import String as string`
提供小写导入别名，不增加一层函数或类型包装。用户模块也可以继续重导出：

```novella
// facade.nov
pub from "std:site" import String, string, print, println;
pub from "std:algorithm" import all, any, findIndex, count, fold, forEach;
```

下游从自己的 facade 导入后，函数的不安全属性、类型身份和泛型单态化仍指向原定义。
`std:site` 属于 std 层；无标准库环境应直接导入所需的 core / alloc 模块。

## 无标准库与无分配环境

入口写 `@no_std;` 可关闭默认环境（`std:site`）注入，并只允许导入 core / alloc 层模块：
core 始终可用；alloc 需要托管运行时（`--runtime managed`，裸机还需平台提供
`novella_platform_alloc` / `novella_platform_free` / `novella_platform_panic`）；
`std:io` / `std:site` 等 std 层模块在 `@no_std` 下报错。
该指令不改变平台启动代码和 C 链接环境，也不限制用户自行声明 `extern`。

未导入 `std:string` 时，普通 / raw 字符串字面量降为只读 UTF-16 指针（`u16*`），f-string 报错，
字节串仍可原生编译；导入 `std:string` 后字面量与 f-string 的行为和常规模式一致。

入口写 `@no_alloc;` 将标准库导入限制为 core 层：它隐含 `@no_std;` 的全部语义（不注入
`std:site`、禁止 std 层），并进一步拒绝 alloc 层模块——`from "std:string" import String;`
或 `from "std:ffi" import ...;` 会报「属于 alloc 层，@no_alloc 环境只能导入 core 层模块」。
此时可用的是 `std:math`、`std:mem`、`std:bits`、`std:algorithm` 等 core 层模块，
其中 `std:math` 的浮点声明仅在 `target_has_float` 时可用。普通 / raw 字面量仍是只读 UTF-16 指针，f-string 一律报错。
指令同样只能在入口模块作为独立无参语句声明一次。它不覆盖托管运行时能力：若仍使用
`--runtime managed`，用户自定义 class 仍可分配；需要整个程序零分配时，还须使用 `--runtime none`
或自行保证不创建托管对象。

可增长的 ARC 容器 `Vector<T>` 仍在规划中，当前标准库没有提供它；内建 `T[N]` 不管理数组本体的引用计数。
