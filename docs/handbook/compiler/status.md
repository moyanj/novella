# 实现边界

本页依据当前源码、现有原生回归用例和仓库示例整理。语言设计稿、早期交接快照和路线图
可能描述目标或历史状态，不能直接作为可执行能力清单。

## 分三层验证

| 层次 | 验证命令 | 说明 |
| --- | --- | --- |
| 前端 | `novella check file.nov` | 词法、语法、语义成立 |
| HIR | `novella compile file.nov --emit hir` | 能降级到明确类型与控制流 |
| 原生 | `novella compile file.nov -o app`，再执行 | 能发射、链接并产生期望行为 |

只跑 `check` 不能证明原生可运行；只成功链接也不能证明生命周期、输出或 ABI 正确。

## 已接通的主要路径

| 范围 | 当前能力与限制 |
| --- | --- |
| 值与控制流 | 标量、数组、元组、struct、分支、循环、match；具体操作仍受类型与目标约束 |
| 对象 | class、继承、方法、ARC、weak、聚合托管字段释放 |
| 字符串 | 静态 UTF-8 `CStr` 字面量、UTF-8 `String`、格式化与安全内容操作 |
| 泛型 | 函数、类型与方法按具体类型单态化；未完成实例化的形参不能进入 HIR |
| trait | 静态约束调用、关联类型、默认方法与拥有型 `dyn` 动态派发 |
| 函数值 | 直接函数、无捕获 lambda、标量/指针 C ABI 回调 |
| 目标 | Linux / Windows / macOS × x86_64 / AArch64 六个宿主目标；另有 x86_64 裸机 ELF |

六个宿主目标均有 O0/O2 对象格式回归（ELF、COFF、Mach-O）。标准库支持范围不同：Linux
x86_64/AArch64 已实现文件、目录、网络与进程后端；Windows/macOS 已实现基础环境、时钟、
睡眠、随机源和标准输出，完整文件、网络、进程后端尚未移植。执行验证也不等同：Linux
x86_64 原生、AArch64 Linux 使用 QEMU 做基础验证、Windows x86_64 使用 Wine 做基础验证；
Windows AArch64 与 macOS 目前以对象生成验证为主。链接还需要目标平台对应工具链及 SDK/sysroot。

## 不应当作已落地的能力

- `throw`、`try/catch/finally`、`yield`：前端可表达，不代表 HIR 已支持异常展开或挂起；
  类型规则见[异常与错误传播](../reference/exceptions.md)。
- `async/await`：不作为当前原生执行能力承诺。
- 捕获局部变量的 lambda：不能用无捕获函数降级的结果推断闭包环境已实现。
- 联合类型运行时表示：不能把语义类型集合原样交给后端。
- `with` 资源钩子：当前降级不自动调用 `__enter` / `__exit`。
- 任意平台与外部 ABI：目标 JSON 不自动增加新后端；聚合按值 C ABI 不在已支持范围内。

## 自己复验

在仓库根目录执行：

```bash
novella check examples/generics.nov
novella compile examples/generics.nov --emit hir -o generics.hir.json
novella compile examples/generics.nov -o generics
./generics

novella compile examples/dyn-traits.nov -o dyn-traits
./dyn-traits
```

两个示例的预期退出码均为 `0`。新增能力时应同时更新实现、可执行回归和本页；
异常、对象生命周期和 ABI 等边界需要验证真实运行结果。
