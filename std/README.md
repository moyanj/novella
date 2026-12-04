# 标准库

标准库优先用 Novella 实现算法，只在托管运行时和宿主系统边界声明 `extern`。
`String` 是 UTF-8 class；普通 / raw 字面量是无需分配的安全 `CStr` 值。默认环境 `site` 提供 `CStr`、`Text`、`String`、其导入别名 `string`、
`print` 和 `println`，用户本地声明优先于默认环境。这些名字也可从 `std:site` 显式导入或重导出。
标准库身份由配置的 std 根目录及类型声明确定；同名用户 class 不触发字符串特殊降级。
`docs/stdlib-design.md` 中尚未落地的模块和接口仍是设计草案，以本文件及源码为准。
面向使用者的接口说明与示例见 `docs/handbook/library/`；本文件描述分层、约束与平台边界。
`std:exception` 由编译器内建提供，不对应本目录中的文件；`throw` / `try` / `catch` 规则见
`docs/handbook/reference/exceptions.md`。

## 目录与导入

```text
std/
├── core/          # 无分配：cstr、utf8、mem、math、bits、algorithm、hash
├── alloc/         # 托管分配：string、bytes、option、result、utf16
├── collections/   # 容器：vector、map、set、deque、heap（alloc 层）
├── path/          # Unix 路径词法操作（alloc 层）
├── convert/       # 有溢出检查的整数解析（alloc 层）
├── io/            # 输出、拥有型文件描述符、标准流和错误码
├── fs/            # 文件读写、元数据、目录枚举
├── env/           # 命令行参数、环境变量、当前目录
├── net/           # DNS、TCP、UDP
├── process/       # Command、Child、退出状态和输出捕获
├── time/          # 单调时钟、Unix 时间、睡眠
├── random/        # 系统随机字节与无偏整数采样
├── sys/           # ffi（alloc）；host、console、args、text、environment 与各平台子目录
├── site.nov       # 默认环境入口与公开重导出
└── modules.toml   # 模块路径到 core / alloc / std 层级的唯一清单
```

显式导入使用完整目录路径，例如 `from "std:core/mem" import sizeOf;`、
`from "std:alloc/option" import Option, some, none;`、`from "std:collections/vector" import Vector;`。
`std:io` 由既有目录模块规则解析到 `io/lib.nov`。目录与层级分别表达职责和依赖约束，
其中 collections 属于 alloc，sys/ffi 也允许无宿主环境使用 runtime 声明。
旧平铺导入直接替换为上述路径，不保留重复门面文件。

## 分层与外部边界

`modules.toml` 声明每个模块的层级，编译器据此判断 `@no_std`（以及更强、只允许 core 层的
`@no_alloc`）环境可导入哪些模块：

| 模块 | 层级 | 说明 |
| --- | --- | --- |
| `std:core/math` | core | 整数工具跨目标可用；f64 函数与常量按浮点能力条件编译 |
| `std:core/cstr` | core | 静态 UTF-8 字面量与 `Text` 字节读取协议 |
| `std:core/utf8` | core | 严格 UTF-8 解码、合法前缀与完整校验 |
| `std:core/hash` | core | 非加密整数与文本哈希 |
| `std:core/mem` | core | 纯 Novella 字节复制、移动、填充和比较，无分配 |
| `std:core/bits` | core | 纯 Novella 整数位运算工具 |
| `std:core/algorithm` | core | 无分配泛型区间算法，使用单态化和函数回调 |
| `std:sys/ffi` | alloc | runtime 分配、释放与终止边界 |
| `std:alloc/string` | alloc | UTF-8 `String`，含纯 Novella 数值格式化 |
| `std:alloc/option` / `std:alloc/result` | alloc | 显式可选值与可恢复错误 |
| `std:collections/vector` | alloc | 安全可增长序列 |
| `std:collections/map` / `std:collections/set` | alloc | 分离链哈希表与集合 |
| `std:collections/deque` / `std:collections/heap` | alloc | 环形双端队列与二叉最小堆 |
| `std:alloc/bytes` | alloc | 连续字节缓冲区与严格 UTF-8 转换 |
| `std:alloc/utf16` | alloc | OS 宽字符边界的严格转码；公开文本仍为 UTF-8 |
| `std:path` / `std:convert` | alloc | 路径词法操作、有检查的整数解析 |
| `std:io` | std | UTF-8 标准输出；按平台选择 syscall、libSystem 或 Win32 |
| `std:io/handle` / `std:io/error` | std | 拥有型 fd、标准输入输出错误返回、Linux 错误码 |
| `std:fs` / `std:env` | std | 文件系统、参数、环境、当前目录 |
| `std:net` / `std:process` | std | DNS、TCP、UDP、子进程 |
| `std:time` / `std:random` | std | 系统时钟、睡眠、系统随机源 |
| `std:sys/host` / `std:sys/args` / `std:sys/text` | std | 宿主 ABI 与有 NUL 检查的参数编码 |
| `std:site` | std | 公开重导出默认环境中的字符串与输出接口 |

core 不使用堆，也不调用 OS 服务；alloc 需要托管运行时；std 需要宿主 libc / OS。
未在清单中声明的模块按 std 处理。`std:sys/ffi` 允许 alloc 层引用通用 runtime。
Linux 文件、目录、socket、时间和随机源直接调用内核；C 只承担寄存器约定、POSIX 参数保存及
opaque spawn actions 大小/环境地址适配。DNS、环境与 posix_spawn 的系统 ABI 仍依赖 libc。
Windows 使用 Win32 宽字符接口；Darwin 使用 libSystem 的稳定 ABI。缓冲区、转码、重试、
参数解析与双管道捕获都在 Novella 中。core / alloc 不得反向依赖这些 std 层模块。

`std:core/mem` 源码不声明或显式调用 libc 的 `mem*`。LLVM 优化仍可能把字节循环转成隐式内存 helper，
因此裸机 support 归档继续保留；这与托管 runtime 的分配和 ARC 依赖无关。

## 不安全接口与跨平台约束

`unsafe func` 声明调用方必须证明的安全契约；直接调用或经 `unsafe func (...) -> T` 函数值调用，
都必须处于显式 `unsafe { ... }` 块中。函数体不会自动进入不安全上下文，仍需为原始内存访问写出
`unsafe` 块。`extern` 隐含同样的调用约束，不能经函数值或重导出转换成安全函数；
同签名的安全函数可以作为不安全回调使用，反向转换被拒绝。

`std:core/mem`、`std:core/algorithm`、`String.unitAt` 与 `String.writeUtf8` 是不安全接口；
`String.codeUnitAt`、字符串下标和 `print` / `println` 提供有检查或自行建立前提的安全入口。
所有区间长度和下标使用 `usize`；内存移动不依赖指针宽度、指针转整数或跨对象地址排序。
浮点接口与私有实现沿用 `@cfg(target_has_float)` 裁剪，平台外部声明沿用目标条件编译。
内置宿主目标覆盖 Linux / Windows / macOS × x86_64 / AArch64，另有 x86_64 裸机目标。
`@cfg` 可直接修饰 import，关闭的导入不会加载文件或平台 ABI。

| 能力 | Linux x86_64 / AArch64 | Windows x86_64 / AArch64 | macOS x86_64 / AArch64 |
| --- | --- | --- | --- |
| core / alloc、UTF-8 字符串、容器、基础输出 | 已实现 | 已实现 | 已实现 |
| 参数、环境、当前目录、时钟、睡眠、随机源 | 已实现 | 已实现 | 已实现 |
| 拥有型文件/socket、目录枚举、DNS、进程 | 已实现 | 待移植 | 待移植 |
| 本机或模拟器执行证据 | x86_64 原生；AArch64 QEMU 基础验证 | x86_64 Wine 基础验证；AArch64 仅对象 | 仅对象，无 SDK/真机验证 |

六个宿主目标在 O0/O2 下测试 ELF / COFF / Mach-O 的真实架构和格式；这不等于六平台完整 std 已运行。
交叉链接需要对应编译器、链接器和 SDK/sysroot，缺失时直接报告错误，不借用宿主归档。
可用自定义目标的 `linker-flavor = "gnu"` 和 `--linker aarch64-linux-gnu-gcc` 驱动 ARM Linux 链接。
Windows 随目标链接 BCrypt；时钟接口要求 Windows 8+，Darwin 时钟/getentropy 要求 macOS 10.12+。
Linux 元数据采用 statx，需要 Linux 4.11+，不以不完整结构布局模拟旧内核。

## `std:core/mem`

- `sizeOf<T>()` 是安全泛型函数，返回目标布局中的元素大小，包含尾部填充，不读取未初始化值。
- `copy(dst, src, len)` 逐字节复制；源和目标不得部分重叠，允许完全相同。
- `move(dst, src, len)` 允许任意重叠及原地移动；通过元素地址相等判断是否需要倒序复制，
  时间为 O(len)、额外空间为 O(1)，不分配临时缓冲区。
- `fill(dst, value, len)` 用一个 `u8` 值填充区间。
- `compare(a, b, len)` 按无符号字节字典序返回 `-1`、`0` 或 `1`。

四个函数均声明为 `pub unsafe func`。调用方须保证源区间可读、目标区间可写且满足上述重叠规则。
零长度不访问内存，因此允许传入空指针；这些接口不提供越界检查，也不把原始指针变成安全切片。

## `std:core/algorithm`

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
from "std:core/algorithm" import all, fold;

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

## `std:core/math`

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
  不经过 libc 的 `FILE` 缓冲，无需 flush。
- 泛型 `Text` 参数接受 `CStr` 和 `String`，直接按显式长度复制 UTF-8 字节，保留内嵌零。
- `null` 不能作为无类型参数传入；调用方须提供有效的 `Text` 值。
- 缓冲区用 runtime 分配器，上界为 `length() + 1` 字节；加法前检查长度溢出。
  短写会继续写剩余字节；分配失败、写错误或零进展会终止程序，避免静默丢失尾部或无限循环。
- Linux 直接 syscall；macOS 使用 libSystem write；Windows 控制台使用 WriteConsoleW，
  重定向文件/管道使用 WriteFile 保留原始 UTF-8 字节，不改变进程控制台代码页。
  裸机目标不提供本模块。

## `std:alloc/string`

- `length()` 与 `byteLength()` 都返回 UTF-8 字节数。
- `codeUnitAt(index)` 与只读下标 `value[index]` 返回 `u8`；越界终止。
- `charCount()` 统计 Unicode 标量值，不是字素簇数量。
- `slice(start, length)` 按字节索引，要求起止均为 UTF-8 边界，复制数据并返回新 `String`。
  `slice(length(), 0)` 合法；无效范围终止。
- `equals`、`compare`、`concat` 用 Novella 源码实现；比较按 UTF-8 字节顺序。
  `+`、`+=` 调用 `concat`，`==`/`!=` 比较内容；与 `null` 比较保留引用判空语义。
- `startsWith`、`endsWith`、`find`、`contains` 接受 Text；find 返回字节偏移，未找到为 -1。
  `trimAscii` 只去除 ASCII 空白；`split` 按非空 String 分隔符切分并保留空项。
- 缓冲区使用 runtime 分配器；越界、分配失败或长度溢出调用 runtime 的终止入口。
  `concat` 在加法前检查长度上界，`slice` 从已校验的原串长度推得分配上界。
- `fromInteger` / `fromUnsigned` / `fromBoolean` 提供十进制或 `true`/`false` 文本，
  整数转换涵盖 `i64` 最小值与 `u64` 最大值。
- `fromFloat32` / `fromFloat64` 在支持浮点的目标上分别采用 9 / 17 位有效数字的 `%g` 规则，
  覆盖负零、正负无穷与带符号 NaN；由 IEEE 位模式和固定大小的栈上十进制大整数精确展开，
  再按最近偶数舍入、去尾零并选择定点或科学计数法。临时工作区不分配堆内存，结果仍为正常的 ARC `String`。
  输出固定使用 ASCII 小数点和最近偶数舍入，不依赖进程 locale、浮点舍入模式或 `strfromd`。
  该实现优先保证输出契约，不是最短字符串或高速 Ryu 算法。
- `unsafe func unitAt(index)` 按 `u8` 读字节，不做越界校验，调用方保证 `index < length()`。
- `unsafe func writeUtf8(out)` 复制全部字节到 `out`，返回字节数；调用方须提供可写且不与原串重叠的 `length()` 字节空间。
- `String.fromLiteral(CStr)` 安全复制显式长度，保留内嵌零。
- `unsafe String.fromUtf8(bytes, length)` 严格校验后复制，返回 `(boolean, String)`；非法输入返回 `(false, null)`。
- `unsafe String.fromCString(bytes)` 扫描终止零并校验，内嵌零按 C 语义截断；空指针返回失败。

普通 / raw 字面量降为 `CStr`：静态只读 UTF-8 指针与字节长度，存储额外附加一个零，不计入长度。
字面量本身无需 ARC 或分配器。安全 `get(index)` 返回 `(boolean, u8)`；越界不访问内存。
字段私有，跨模块构造或篡改会被拒绝；裸指针 `asPointer()` 和无检查 `unitAt()` 要求 `unsafe`。
f-string 生成 ARC `String`，插值按源码顺序各求值一次，接受 CStr、String、整数、boolean、f32/f64，以及提供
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
pub from "std:core/algorithm" import all, any, findIndex, count, fold, forEach;
```

下游从自己的 facade 导入后，函数的不安全属性、类型身份和泛型单态化仍指向原定义。
`std:site` 属于 std 层；无标准库环境应直接导入所需的 core / alloc 模块。

## 无标准库与无分配环境

入口写 `@no_std;` 可关闭默认环境（`std:site`）注入，并只允许导入 core / alloc 层模块：
core 始终可用；alloc 需要托管运行时（`--runtime managed`，裸机还需平台提供
`novella_platform_alloc` / `novella_platform_free` / `novella_platform_panic`）；
`std:io` / `std:site` 等 std 层模块在 `@no_std` 下报错。
该指令不改变平台启动代码和 C 链接环境，也不限制用户自行声明 `extern`。

未导入 `std:alloc/string` 时，普通 / raw 字符串字面量仍为 core 层的安全 `CStr`，f-string 报错。
导入 `std:alloc/string` 后可用 `String.fromLiteral()` 转换，或使用 f-string；普通字面量类型保持不变。

入口写 `@no_alloc;` 将标准库导入限制为 core 层：它隐含 `@no_std;` 的全部语义（不注入
`std:site`、禁止 std 层），并进一步拒绝 alloc 层模块——`from "std:alloc/string" import String;`
或 `from "std:sys/ffi" import ...;` 会报「属于 alloc 层，@no_alloc 环境只能导入 core 层模块」。
此时可用的是 `std:core/math`、`std:core/mem`、`std:core/bits`、`std:core/algorithm` 等 core 层模块，
其中 `std:core/math` 的浮点声明仅在 `target_has_float` 时可用。普通 / raw 字面量是安全 `CStr`，f-string 一律报错。
指令同样只能在入口模块作为独立无参语句声明一次。它不覆盖托管运行时能力：若仍使用
`--runtime managed`，用户自定义 class 仍可分配；需要整个程序零分配时，还须使用 `--runtime none`
或自行保证不创建托管对象。

## 可选值、错误与容器

`std:alloc/option` 导出 `Option<T>`、`some<T>(value)`、`none<T>()`。`isSome` / `isNone` 检查状态，
`unwrap` 在 None 时终止，`unwrapOr` / `unwrapOrElse` 提供默认值；`map`、`andThen`、`filter` 组合计算。
私有 ARC 载荷区分 `Some(null)` 与 None，不伪造未初始化的 T，因此目前属于 alloc 层。

`std:alloc/result` 导出 `Result<T, E>`、`ok<T, E>(value)`、`err<T, E>(error)`，提供
`isOk` / `isErr`、`ok` / `err`、`unwrap` / `unwrapErr` / `unwrapOr`、`map` / `mapErr` / `andThen`。
这些接口显式返回错误，不依赖异常语法。

`new Vector<T>()` 提供 `length`、`capacity`、`isEmpty`、`reserve(additional)`、`push`、`get`、
`set`、`pop`、`insert`、`remove`、`clear`、`reverse`、`extend` 与 `clone`。
`get` / `pop` / `remove` 返回 Option；越界 set / insert 返回 false。
索引 O(1)，尾部追加摊还 O(1)，插入 / 删除保序 O(n)。容量增长搬运槽位所有权，替换和清空自动释放托管元素。
当前元素采用独立 ARC 载荷，每次 push 额外分配；不承诺 Rust Vec 的内联布局或性能。clone 复制序列，class 元素共享 ARC 引用。

`new Map<K,V>(hash, equal)` 和 `new Set<T>(hash, equal)` 接收哈希与相等回调；相等键必须哈希一致。
Map 的 get / insert / remove 返回 Option；insert 返回旧值。keys / values 返回快照，遍历顺序未指定。
Set 的 insert / remove 返回是否改变集合。两者均提供 length / isEmpty / clear，Map 提供 containsKey，Set 提供 contains。
`std:core/hash.text` 使用 FNV-1a，integer 使用整数混合；二者不用于密码或抵御恶意碰撞。

`new Deque<T>()` 提供 pushFront / pushBack / popFront / popBack / get / length / isEmpty / clear。
`new Heap<T>(compare)` 是最小堆，比较器返回负数 / 零 / 正数；提供 push / pop / peek / length / isEmpty / clear。

迁移为直接替换：原隐式 String 字面量改写为 `String.fromLiteral("文本")`，或在需要插值时使用 f-string；
原 u16 码元下标与切片改为 UTF-8 字节及合法边界。内建 `T[N]` 不管理数组本体的引用计数。

## 连续字节、路径与数值解析

`new Bytes()` 提供 length / capacity / reserve / resize / push / get / set / pop / clear /
truncate / extend / clone。resize 增长时用指定 u8 初始化新增空间；get / pop 返回 Option。
`Bytes.fromText` 按显式长度复制，`toString` 返回 `Result<String, usize>`，错误为首个非法
UTF-8 字节偏移。原始 asPointer / fromPointer 是 unsafe，复制不会转移源内存所有权。

`Path.fromText(text)` 返回 `Result<Path, i32>`，拒绝 NUL 和非法 UTF-8；提供 toString /
isAbsolute / join / components / fileName / parent / extension。它处理 Unix 路径文本，不查
文件系统，不解析符号链接，也不折叠 `..`。绝对右路径替换左路径，空右路径保留左路径；
components 保留 `.` 和 `..`、略过空分量，根信息由 isAbsolute 单独表示。

`parseUnsigned(text, radix)` / `parseInteger(text, radix)` 返回 `Result<u64, usize>` /
`Result<i64, usize>`。radix 为 2..36，支持前导 `+`，有符号接口也支持 `-`；不自动去空白、
不识别进制前缀或分隔符。空输入、无数字的符号、非法字符、无效进制和溢出均返回字节偏移，
覆盖 u64 最大值与 i64 最小值。

## 宿主系统模块

以下完整 API 集合面向 Linux x86_64/AArch64；其他平台的覆盖见上表。均使用 managed runtime。
除解析与 Bytes 自身的偏移错误外，系统 API 统一返回 `Result<T, i32>`：常见正错误码沿用 Linux errno，DNS 的非系统错误为
`65536 + abs(EAI_*)`，可用 `std:io/error.isDnsError` 区分。成功不依赖全局 errno 的旧值。
操作成功且无返回载荷时用 true；分配失败仍遵循 runtime 的 fail-fast 契约。
Windows 未归一化错误为 `131072 + Win32 code`，Darwin 未归一化错误为 `262144 + errno`。

所有路径、主机名、环境键值和命令参数在进入 C 之前拒绝内嵌 NUL，返回 INVALID_INPUT；
不会静默截断。二进制内容允许 NUL。文本解码失败返回 INVALID_UTF8，不做有损替换。

| 模块 | 已实现接口 |
| --- | --- |
| `std:env` | args / argsBytes；var / varBytes；currentDir / currentDirBytes；setCurrentDir；unsafe setVar / removeVar |
| `std:fs` | File.open / openBytes、read / readToEnd、writeAll / writeText、seek、sync、close；read / readText / write / writeText；metadata；readDir / readDirBytes；createDir / removeDir / removeFile / rename |
| `std:io/handle` | stdin / stdout / stderr 返回独立拥有的重复 fd；Handle 支持读取、写全、文本输出、显式关闭与析构关闭 |
| `std:net` | lookupHost；TcpStream.connect、读写、shutdownWrite、close、localPort、setTimeoutMillis；TcpListener.bind / accept；UdpSocket.bind / connect / send / sendTo / receive |
| `std:process` | id；Command.create / fromBytes、arg / argBytes、currentDir、status、output、spawn；Child.id / wait / tryWait / kill |
| `std:time` | monotonicNanos、unixNanos、sleepMillis |
| `std:random` | bytes、nextU64、below（拒绝抽样消除取模偏差） |

- 参数含 argv[0] 和空参数；POSIX 由编译器 C main 包装接收真实 argc / argv，不读取 `/proc`。
  int / void 两种语言入口都支持。`@no_main` 的嵌入场景需要宿主先调用
  `novella_host_args_init(argc, argv)`；未初始化返回 ENODATA。Windows 从 GetCommandLineW
  获取命令行，用 Novella 实现 CRT 引号/反斜杠规则，严格转为 UTF-8，拒绝孤立代理项。
- 字节参数、环境值、目录名和 currentDirBytes 保留非 UTF-8 数据。File.openBytes 允许直接
  打开非 UTF-8 文件名。这些原始字节语义适用于 POSIX；Windows 文本入口严格校验 UTF-8/UTF-16。
  环境变量读取返回 Option；进程级修改因并发安全契约保留 unsafe。
- File.open 的 mode：0 只读、1 创建截断、2 创建追加、3 排他创建；权限受 umask 约束。
  seek 的 origin：0 起点、1 当前、2 末尾；metadata 跟随符号链接。目录枚举不含 `.` / `..`，
  顺序未指定；readDir 返回文本，readDirBytes 返回原始名称快照。
- Handle 为共享资源身份；关闭使所有别名失效，重复关闭成功。读 EOF 返回空 Bytes，短写
  循环补全，EINTR 在底层重试；Linux close 不重试，避免错误关闭被复用的 fd。
- 网络为阻塞接口，支持 IPv4 / IPv6；空监听 host 为通配地址，端口 0 动态分配。
  收发超时以毫秒设置，0 取消超时；不限制 DNS / connect 阶段。TCP 发送抑制 SIGPIPE。
  UDP 空数据报合法；receive 返回 Datagram{bytes, host, port}。超出最大容量返回
  DATAGRAM_TOO_LARGE，已消耗该数据报，绝不把截断载荷当作完整消息。
- Command 继承环境，默认继承工作目录和标准流；currentDir 只改变子进程。参数直接作为
  argv 传入，不隐式经过 shell。output 同时排空 stdout / stderr，保留原始 Bytes；此时
  stdin 仍继承。ExitStatus.code 为 0..255，信号终止时为 -1，signal 单独保存信号编号。
  Child 不自动杀死或回收；调用方必须 wait。kill 发送 SIGKILL，之后仍需 wait。
- 时间单位明确区分纳秒与毫秒；单调时间只用于间隔比较，unixNanos 为 Unix epoch 时间。
  random 使用 getrandom / BCryptGenRandom / getentropy，不退化为时钟种子或伪随机值。

可运行示例见 `examples/system.nov` 和 `examples/tcp-client.nov`。
已移植的跨平台基础子集见 `examples/platform-basics.nov`，可用于交叉链接与运行验证。
`native_host.rs` 使用真实回环 TCP/UDP、文件和子进程，在 O0/O2 下验证上述边界。

## 尚未覆盖

这些模块不等于 Rust 与 Python 标准库的全部集合。当前仍缺线程与同步原语、异步 I/O、
TLS/HTTP、进程管道流式交互与子进程独立环境配置、递归目录操作、完整 Unicode 字符串算法、
序列化和更广泛的数值库；不导出占位模块。Vector 的每元素 ARC 载荷性能限制仍然存在。
