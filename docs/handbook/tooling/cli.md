# 命令行

## 四个入口

| 命令 | 用途 | 默认产物 |
| --- | --- | --- |
| `novella new <path>` | 创建项目，要求目录不存在 | 清单、入口、忽略规则 |
| `novella build` | 构建最近清单所属项目 | `target/<包名>` |
| `novella check <file>` | 词法、语法、语义检查 | 诊断 |
| `novella compile <file>` | 生成程序或导出中间产物 | 由 `--emit` 决定 |

## 导出与优化

```bash
novella compile examples/native-main.nov --emit ast -o output.ast.json
novella compile examples/native-main.nov --emit hir -o output.hir.json
novella compile examples/native-main.nov --emit obj -o output.o
novella compile examples/native-main.nov --emit exe -O2 -o hello
```

`--emit` 接受 `ast`、`hir`、`obj`、`exe`，默认 `exe`。
不写 `-o` 时分别使用 `output.ast.json`、`output.hir.json`、`output.o`、`a.out`。
AST 导出包含 token 与 AST 数据。优化级别为 `0`、`1`、`2`、`3` 或 `s`。

## 常用配置

| 参数 | 含义 |
| --- | --- |
| `--std-root <dir>` | 标准库目录 |
| `--target <triple-or-json>` | 选择目标；自定义 JSON 需要 `-Z custom-targets` |
| `--runtime managed\|none` | 运行时模式 |
| `--code-model small\|kernel` | 由目标校验允许的代码模型 |
| `--feature <name>` | 启用 feature，可重复 |
| `--cfg <condition>` | 注入条件编译条件，可重复 |
| `--check-cfg <declaration>` | 校验 cfg 键和值，可重复 |
| `--linker <path>` | 链接驱动 |
| `--entry <symbol>` | 最终映像入口 |
| `--linker-script <path>` | 链接脚本 |
| `--link-object <path>` | 附加目标文件，可重复 |

```bash
novella check examples/native-main.nov --cfg 'build_mode="debug"'
novella check --print target-list
novella check --print target-spec-json --target x86_64-unknown-none-elf
novella build --verbose
novella build --no-cache
```

`--print` 查询可以不提供入口文件。`--verbose` 与 `--no-cache` 属于 `build`，
不能直接套到其他子命令。

## 诊断与排查

先定位源码位置和稳定的 `NVLxxxx` 错误码，再判断失败属于前端、HIR、代码生成还是链接。
不要按消息文本编写自动化断言，消息会随可读性调整。

| 现象 | 检查顺序 |
| --- | --- |
| 无法加载 `std:` 模块 | `--std-root` 路径、模块文件、层级限制 |
| `check` 成功但 `compile` 失败 | 导出 HIR，核对尚未降级的构造 |
| 缺程序入口 | 顶层 `main`，或裸机下明确选择 `@no_main` 与外部入口 |
| 链接失败 | 目标、链接器、额外对象、未解析外部符号 |
| 构建未命中缓存 | 使用 `build --verbose` 读取失效原因 |
