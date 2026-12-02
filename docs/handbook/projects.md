# 项目与模块

## 项目布局

```text
hello/
├── nov.toml
├── src/
│   ├── main.nov
│   └── arithmetic.nov
└── target/
    └── hello
```

```toml title="nov.toml"
[package]
name = "hello"
version = "0.1.0"
```

`novella build` 从当前目录向上寻找最近的 `nov.toml`，以 `src/main.nov` 为入口，
默认输出 `target/<package.name>`。清单存在但无效时会立即报错，不会继续寻找上层项目。
包名以 ASCII 字母或数字开头，后续只允许字母、数字、`-` 和 `_`。

## 拆分模块

```text title="src/arithmetic.nov"
pub func add(left: i32, right: i32) -> i32 {
    return left + right;
}
```

```text title="src/main.nov"
from "arithmetic" import add;

func main() -> int {
    return add(20, 22);
}
```

`pub` 将声明公开给导入者。相对导入从当前模块所在目录解析；
标准库使用 `std:` 前缀和目录路径，例如 `from "std:core/math" import abs;`。
模块路径使用 `/` 分段，不写 `.` 或 `..` 段；用 `super:` 从上级目录解析，
用 `@:` 从最近的 `nov.toml` 所在目录解析。先查找 `.nov` 文件，再查找目录中的 `lib.nov`。
具名导入也可用 `as` 指定本地别名。

## 标准库定位

定位失败时，先显式指定标准库目录：

```bash
novella check src/main.nov --std-root /absolute/path/to/novella/std
novella build --std-root /absolute/path/to/novella/std
```

路径应指向包含 `modules.toml` 和 `.nov` 模块的 `std/` 本身。
导入权限还受 `@no_std`、`@no_alloc` 和所选运行时约束，见[标准库](language/stdlib.md)。

## 构建缓存

项目构建默认使用 `target/.novella-cache/v2/` 中的目标文件缓存：

```bash
novella build --verbose
novella build --no-cache
```

命中后跳过前端、HIR 和 LLVM 发射，重放诊断并重新链接。
编译器、LLVM、目标、配置和全部观察到的输入内容参与缓存身份。
`compile` 与 `check` 不使用这个项目构建缓存。它不是模块级增量编译，也不缓存最终可执行文件。
