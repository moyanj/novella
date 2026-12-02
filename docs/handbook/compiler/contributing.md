# 架构与贡献

## 从源码到 ELF

```text
源文件 → lexer → parser → sema → HIR → LLVM → 目标文件 → 链接器 → ELF
                           ↑
                  目标描述 / cfg / 标准库
```

| 层 | crate 或目录 | 职责 |
| --- | --- | --- |
| 基础协议 | `novella-core`、`novella-ast` | Span、诊断、模块键、AST 与共享配置 |
| 前端 | `novella-lexer`、`novella-parser`、`novella-sema` | 切词、语法树、类型与语义 |
| 目标 | `novella-target` | 目标描述与条件编译的统一校验 |
| 中间表示 | `novella-hir` | 明确类型、控制流、布局与所有权操作 |
| 发射 | `novella-codegen` | 消费 HIR，经 inkwell / LLVM 发射对象 |
| 运行时 | `novella-runtime` | ARC、分配边界与内存 support |
| 工具 | `novella-cli`、`novella-lsp` | 命令分发、缓存、链接与编辑器协议 |
| 标准库 | `std/` | Novella 编写的 core / alloc / std 模块 |

`analyze_with_options` 是语义分析入口，`build_hir` 接收分析结果，
`emit_artifact` 负责对象发射。`SemaResult.modules` 已包含源码、token 流和 AST，
下游不得重新跑 lexer/parser。前端与 HIR 不引入 LLVM 类型。

## 检查命令

```bash
just check
just lint
just fmt-check
just test
just gen-syntax-check
just docs-build
```

按变更范围选择针对性回归。语言规则断言使用稳定的 `NVLxxxx` 诊断码，
不要锁定可读消息。原生能力需要编译并运行，不能用“静态检查成功”替代。

## 事实源与同步

- 修改 lexer 声明后，用 `just gen-syntax` 更新 TextMate 语法，再执行一致性检查。
- TokenKind 或 AST 语法变化需同步 `grammar/*.g4`；文法用于对齐，不取代手写解析器。
- 目标合法性在 `TargetSpec::validate`；不要在调用方各自猜测目标能力。
- 字节偏移换算集中在 LSP `source.rs`，模块键归一化集中在 core `path.rs`。
- 发布可运行能力时同步[实现边界](status.md)，保留边界与复验命令。

## 深入阅读现有资料

新手册位于 `docs/handbook/`；同级的历史设计与交接文档保留在仓库中供源码研究。
以下链接指向源码仓库，内容会随主分支演进：

- [编译器完整旅程](https://github.com/moyanj/novella/blob/main/docs/program-deep-dive.md)
- [HIR 交接与当前契约](https://github.com/moyanj/novella/blob/main/docs/hir-handover.md)
- [语义覆盖矩阵](https://github.com/moyanj/novella/blob/main/docs/sema-coverage.md)
- [目标描述](https://github.com/moyanj/novella/blob/main/docs/target.md)
- [裸机链接契约](https://github.com/moyanj/novella/blob/main/docs/freestanding.md)
- [构建缓存](https://github.com/moyanj/novella/blob/main/docs/compile-cache.md)

深度文档中的历史快照可能与当前源码不同，引用前先检查修订说明和实现。
