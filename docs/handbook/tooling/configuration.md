# 项目配置

`nov.toml` 同时标识项目根和保存构建选项。
`novella build` 从当前目录向上寻找最近清单；遇到存在但无效的清单立即报错，
不会悄悄采用更远上层项目的配置。

## 包与入口

```toml
[package]
name = "hello"
version = "0.1.0"

[build]
target = "x86_64-unknown-linux-gnu"
runtime = "managed"
code-model = "small"
opt-level = "default"
```

当前单可执行项目入口固定为 `src/main.nov`，默认产物是 `target/<package.name>`。
`version` 由项目模板写入，不应从这个字段推断已经存在包注册表、依赖解析或发布工作流。

## build 字段

| 字段 | 类型 | 用途 |
| --- | --- | --- |
| `target` | 字符串 | 内置 triple 或自定义 JSON 路径 |
| `runtime` | 字符串 | `managed` / `none` |
| `code-model` | 字符串 | 由目标允许的模型 |
| `opt-level` | 字符串 | `none`、`less`、`default`、`aggressive`、`size` |
| `linker` | 字符串 | 链接器命令或路径 |
| `entry` | 字符串 | 入口符号 |
| `linker-script` | 字符串 | 链接脚本路径 |
| `link-object` | 字符串数组 | 附加目标文件 |

构建字段使用 kebab-case。未知 build 字段不会被当作无害注释吞掉；
配置拼写应与实际解析器一致。

清单优化级别使用枚举名称，依次对应命令行的 `-O0`、`-O1`、`-O2`、`-O3`、`-Os`。
例如 `opt-level = "default"` 对应 `-O2`，清单不能直接填写字符串 `"2"`。

## 合并顺序

CLI 显式选项优先于清单，合并后再使用最终目标的默认值。
例如从默认 Linux 改为裸机目标时，应采用裸机默认 runtime 与代码模型，
不能把早先宿主默认值误当作用户明确选择带过去。

CLI 非空的 `--link-object` 列表整体覆盖清单列表，不是追加到原列表。
批量链接前应确认实际对象集合，防止旧启动对象仍被无意加入。

## 路径基准

清单中的链接脚本、对象文件与带目录分量的链接器路径，相对项目根解析。
CLI 路径相对命令执行目录解析。
单纯的链接器命令名仍由 `PATH` 查找，不会强行拼到项目根。

```toml
[build]
target = "x86_64-unknown-none-elf"
runtime = "none"
code-model = "kernel"
linker = "ld.lld"
entry = "_start"
linker-script = "platform/kernel.ld"
link-object = ["platform/boot.o"]
```

此清单假定对应脚本与对象已经存在。它不会生成启动代码或中断环境。
自定义目标还要求 CLI 开启 `-Z custom-targets`，见[目标指南](targets.md)。

## 检查有效配置

先用 `--print target-spec-json` 查看目标描述，再用 `build --verbose` 查看构建阶段与缓存。
若 CLI 与编辑器表现不同，检查工作目录、最近清单、标准库根及目标选项，
不要先修改源码绕开一个实际由配置导致的问题。
