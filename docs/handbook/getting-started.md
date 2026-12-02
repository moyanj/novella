# 安装与第一个程序

编译器开发环境以 Linux x86-64 为主；Novella 原生对象发射覆盖 Linux、Windows、macOS
的 x86_64 与 AArch64，另有 x86_64 裸机目标。这里用默认 Linux 目标创建一个返回 `0` 的程序。

## 准备工具链

需要支持 edition 2024 的 Rust 稳定工具链、LLVM 23.1 开发环境及动态库、`clang`。
裸机链接另需 `ld.lld`。源码中的 `novella-codegen` 使用 inkwell 的
`llvm23-1-prefer-dynamic` 特性，LLVM 主版本不匹配会阻止构建。

```bash
git clone https://github.com/moyanj/novella.git
cd novella
rustc --version
llvm-config --version
clang --version
cargo build --release -p novella
export PATH="$PWD/target/release:$PATH"
```

`PATH` 的设置只对当前终端生效。编译器与标准库的安装打包仍在演进；从源码树运行时，
可显式用 `--std-root` 指向仓库的 `std/`，避免把标准库定位问题误认为语法问题。

## 创建项目

在准备放置项目的目录运行：

```bash
novella new hello
cd hello
novella build
./target/hello
echo $?
```

预期退出码为 `0`。`new` 创建 `nov.toml`、`src/main.nov` 和忽略构建产物的 `.gitignore`；
它要求目标目录尚不存在。

生成的入口内容如下：

```text title="src/main.nov"
func main() -> int {
    return 0;
}
```

## 写一个可观察的程序

将入口替换为：

```text title="src/main.nov"
func square(value: i32) -> i32 {
    return value * value;
}

func main() -> int {
    let answer: i32 = square(6) + 6;
    println(f"answer = {answer}");
    return 0;
}
```

重新运行 `novella build`，再执行 `./target/hello`，预期打印 `answer = 42`。
默认环境提供 `println` 和 `String`，无需显式导入。`println` 接收字符串，
输出数字时用 `f"{answer}"` 格式化。

## 单文件工作流

在 Novella 仓库根目录执行：

```bash
novella check examples/native-main.nov
novella compile examples/native-main.nov -o native-main
./native-main
echo $?
```

这个仓库示例返回 `42`。Shell 显示非零是程序主动返回的结果，不代表编译失败。
编译器自身失败时则会输出诊断并返回非零。

下一步：[项目与模块](projects.md)介绍文件布局；[基础语法](language/basics.md)解释类型和控制流。
