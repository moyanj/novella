# 术语表

| 术语 | 在本项目中的含义 | 延伸阅读 |
| --- | --- | --- |
| ABI | 调用边界的参数、返回值与机器表示约定 | [FFI](../reference/unsafe.md) |
| ARC | 强引用计数维护托管对象存活，归零清理 | [对象与内存](../language/memory.md) |
| AST | 保留源代码结构的抽象语法树 | [架构](../compiler/contributing.md) |
| cfg | 分析阶段选择声明的目标或自定义条件 | [指令](../reference/attributes.md) |
| core / alloc / std | 标准库从无堆到宿主服务的能力层级 | [标准库](../language/stdlib.md) |
| dyn | 携带载荷与见证信息的拥有型动态派发值 | [trait](../language/generics.md) |
| ELF | 当前原生链路输出的目标或可执行文件格式 | [目标](../tooling/targets.md) |
| FFI | Novella 与外部符号/调用约定之间的边界 | [FFI](../reference/unsafe.md) |
| HIR | 明确类型、布局、控制流与所有权操作的中间表示 | [架构](../compiler/contributing.md) |
| lexer | 把源文本切分为 token 的词法器 | [词法](../reference/lexical.md) |
| LSP | 编辑器与语言服务器交换请求和诊断的协议 | [编辑器](../tooling/editor.md) |
| managed | 支持托管对象与相关运行时服务的模式 | [目标](../tooling/targets.md) |
| parser | 根据 token 建立 AST 的解析器 | [架构](../compiler/contributing.md) |
| sema | 名字解析、类型与规则检查等语义分析 | [实现边界](../compiler/status.md) |
| Span | 源码中以字节偏移表示的位置范围 | [架构](../compiler/contributing.md) |
| trait | 由显式实现满足的能力与关联类型契约 | [trait](../language/generics.md) |
| unsafe | 由程序员承担额外安全前提的操作上下文/函数契约 | [unsafe](../reference/unsafe.md) |
| UTF-8 字节 | `String.length()`、下标和切片偏移使用的单位 | [String](../library/string.md) |
| Unicode 标量值 | `String.charCount()` 统计的值；不等于字素簇 | [String](../library/string.md) |
| weak | 不使对象保持存活的弱引用关系 | [内存](../language/memory.md) |
| 单态化 | 为具体类型实参生成泛型实例 | [泛型](../language/generics.md) |
| 见证 | 动态值或能力调用使用的实现与方法信息 | [trait](../language/generics.md) |
| 名义身份 | 类型以声明身份区分，不仅比较字段形状 | [类型](../reference/types.md) |
| 目标描述 | 统一承载布局、能力、发射与链接规则的数据 | [目标](../tooling/targets.md) |

## 容易混淆的几组词

**可解析、可检查、可降级、可运行**分别对应语法、语义、HIR 和原生执行证据。
一段源码出现在示例文件中，也不能跳过确认它在哪个层次得到验证。

**值与引用**描述赋值和存储语义，**安全与不安全**描述操作需要谁建立前提。
struct 不是天然免除托管字段清理的裸字节，class 也不是任意指针操作的安全包装。

**标准库层级、runtime 与 target**分别描述允许导入的模块、运行时能力和机器平台。
`no_std`、`runtime=none` 与裸机不能互相替换。

**UTF-8 字节、Unicode 标量值和字素簇**是不同计量单位。
Novella 的 String 长度与索引使用 UTF-8 字节；`charCount()` 统计标量值，不做字素簇切分。
