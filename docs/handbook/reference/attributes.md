# 编译器指令与条件编译

编译器指令描述入口环境、目标条件或符号要求。
入口级指令和附着在声明前的条件编译指令具有不同位置，不应把它们当作任意运行时函数调用。

## 入口环境

| 指令 | 效果 |
| --- | --- |
| `@no_std;` | 仅允许 core / alloc 层标准库，alloc 还需 managed 运行时 |
| `@no_alloc;` | 隐含 no_std，只允许 core 层标准库 |
| `@no_main;` | 不查找 Novella main，不生成宿主 main 包装 |
| `@export("name")` | 指定声明导出的外部符号名 |

这些指令不替代目标选择。默认 Linux 目标下写 `@no_std` 仍是宿主程序；
裸机则需要选择裸机目标并提供所需入口指令。`--runtime none` 是运行时能力限制，
不只是一条标准库导入规则。

## 条件编译

```text
@cfg(target_os = "linux")
func platformName() -> String { return "linux"; }

func main() -> int {
    println(platformName());
    return 0;
}
```

`@cfg` 在分析阶段决定声明是否参与后续处理。
这与运行时 `if` 不同：被裁剪掉的声明不能再被无条件引用。
库中按目标提供不同外部声明时，应同时检查导入者是否在相同条件下使用这些接口。

## 谓词

常用键包括 `target_os`、`target_arch`、`target_family`、`target_vendor`、
`target_env`、`target_abi`、`target_endian`、`target_pointer_width`、`target_feature`、`feature`。
常用裸条件包括 `unix`、`windows`、`target_has_float`。

组合使用 `all(...)`、`any(...)`、`not(...)`。
标准库浮点声明通过 `target_has_float` 裁剪，不能只看目标三元组名称是否像常见桌面平台。
`target_family` 可以具有多个值，判断时应按谓词语义使用。

## 从 CLI 注入与校验

```bash
novella check examples/native-main.nov --feature tracing
novella check examples/native-main.nov --cfg 'build_mode="debug"'
novella check examples/native-main.nov --check-cfg 'values(build_mode,"debug","release")'
```

`--feature` 和 `--cfg` 可重复指定；Shell 引号用于保护包含双引号的值。
`--check-cfg` 声明允许出现的键和值，可发现拼写错误，而不是悄悄选错一个分支。
注入的自定义条件不能把实际机器码后端变成另一个平台。

## 目标一致性

CLI 的 `--target-os`、`--target-arch`、`--target-family` 应与最终目标描述一致。
目标描述、条件视图和 HIR 的布局选择必须保持同一来源，
不能让 `usize` 按一个位宽检查，最后按另一个位宽发射。
自定义目标的校验与只分析目标见[目标指南](../tooling/targets.md)。
