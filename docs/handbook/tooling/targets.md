# 目标与裸机

## 原生目标

| 目标 | 默认 runtime | 默认代码模型 | 浮点 |
| --- | --- | --- | --- |
| `x86_64-unknown-linux-gnu` | `managed` | `small` | 允许 |
| `aarch64-unknown-linux-gnu` | `managed` | `small` | 允许 |
| `x86_64-pc-windows-gnu` | `managed` | `small` | 允许 |
| `aarch64-pc-windows-msvc` | `managed` | `small` | 允许 |
| `x86_64-apple-darwin` | `managed` | `small` | 允许 |
| `aarch64-apple-darwin` | `managed` | `small` | 允许 |
| `x86_64-unknown-none-elf` | `none` | `kernel` | 禁用 |

目标描述是配置事实源，由 `TargetSpec::validate` 校验。
选择优先级为 CLI `--target`、清单 `build.target`、默认内置目标。
`--target-os`、`--target-arch` 和 `--target-family` 不是后端切换捷径，必须与实际目标一致。
六个宿主目标均可发射对应架构和对象格式；交叉链接仍需匹配的链接器、系统库和 SDK/sysroot。
Linux ARM64 可使用目标工具链（例如 `aarch64-linux-gnu-gcc`）完成交叉链接。标准库 API
覆盖范围与对象发射范围不同，Windows/macOS 的文件、网络和进程后端仍待移植，见
[实现边界](../compiler/status.md)。

## 先发射裸机对象

```text title="kernel.nov"
@no_std;
@no_main;

@export("kernel_run")
func run() -> i32 {
    return 42;
}
```

```bash
novella compile kernel.nov --emit obj -o kernel.o \
  --target x86_64-unknown-none-elf --runtime none --code-model kernel
```

这个命令生成目标文件，无需链接脚本，也不会生成可启动内核。
裸机入口必须同时声明 `@no_std;`（或更强的 `@no_alloc;`）和 `@no_main;`。
`@export` 指定对外符号；启动代码应按选定 ABI 调用它。

## 链接最终映像

具备自己的 `boot.o`、`kernel.ld` 和 `_start` 后，再执行：

```bash
novella compile kernel.nov -o kernel.elf \
  --target x86_64-unknown-none-elf --runtime none --code-model kernel \
  --linker ld.lld --entry _start --linker-script kernel.ld --link-object boot.o
```

链接脚本与启动对象属于你的平台实现，仓库不会凭参数自动生成它们。
裸机链接不添加宿主 CRT 或 libc。`runtime=none` 禁止托管对象能力，
但不保证 LLVM 不需要内存 support helper。

`@no_std` 只控制标准库层级，不等于选择裸机或关闭托管运行时。
裸机也可显式选择 managed，但需满足分配器等平台契约。

## 自定义描述

```bash
novella check --print target-spec-json --target x86_64-unknown-none-elf > bare.json
novella check kernel.nov -Z custom-targets --target ./bare.json
```

可从内置描述导出后修改差异。描述可用于分析不代表能发射机器码；
`emit` 缺省的描述不能声明链接参数，下游也不会猜测一个后端。
