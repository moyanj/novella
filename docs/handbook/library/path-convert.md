# 路径与解析：`std:path` 与 `std:convert`

两个模块属于 alloc 层。`std:path` 是纯词法操作，不会访问文件系统；
`std:convert` 是不依赖宿主 locale 的整数解析。两者都返回显式结果，不抛异常。

## `Path`

`Path` 包装一个 UTF-8 文本，只把 `/` 当作分隔符，不识别反斜杠、盘符或 URI 方案。
构造与变换都只操作字符串，不判断路径是否存在，也不消解符号链接，更不折叠 `..`。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `Path.fromText(text)` | `Result<Path, i32>` | 拒绝含 NUL 的输入（`22`）与非法 UTF-8（`84`） |
| `toString()` | `String` | 取回原始文本 |
| `isAbsolute()` | `boolean` | 非空且以 `/` 开头 |
| `join(other)` | `Path` | `other` 为绝对路径或自身为空时返回 `other`，否则补 `/` 后拼接 |
| `components()` | `Vector<String>` | 按 `/` 切分，跳过空分量 |
| `fileName()` | `Option<String>` | 忽略尾部斜杠后的最后一段 |
| `parent()` | `Option<Path>` | 词法截断到上一层 |
| `extension()` | `Option<String>` | 最后一个 `.` 之后的部分 |

`parent` 保留分隔符：`a/b/c` 的父路径是 `a/b/`，根目录 `/` 的父路径仍是 `/`，
不含分隔符的相对路径（如 `name`）返回空路径 `""`。
`extension` 对 `.bashrc` 这类点开头文件名返回 `None`，`name.` 返回空字符串。
需要真实文件行为时先用 `std:fs` 校验，再做读取或枚举。

```text
from "std:path" import Path;

func main() -> int {
    let base = Path.fromText("/usr/local");
    if (base.isErr()) { return 1; }
    let relative = Path.fromText("bin/novella");
    if (relative.isErr()) { return 2; }
    let joined = base.unwrap().join(relative.unwrap());
    println(joined.toString());
    return 0;
}
```

输出为 `/usr/local/bin/novella`。`join` 不做规范化，重复斜杠或 `..` 会原样保留；
跨平台路径字符串应交给目标平台的接口解释，模块不猜测运行平台。

## `std:convert`：整数解析

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `parseUnsigned(text, radix)` | `Result<u64, usize>` | 解析非负整数，`radix` 取值 `2..36` |
| `parseInteger(text, radix)` | `Result<i64, usize>` | 允许前导 `+` / `-`，范围到 `i64` 两端 |

错误值是该文本中首个非法字节的偏移：非法数字、超出进制范围的字符或导致溢出的字符。
基数越界、空文本或只有符号时返回 `0` 或符号之后的偏移。解析使用 ASCII 数字与字母，
`a`–`z` / `A`–`Z` 表示 `10`–`35`；不接受前导空白、下划线、`0x` 前缀或千位分隔符，
也不读取宿主 locale。

```text
from "std:convert" import parseInteger, parseUnsigned;

func main() -> int {
    let count = parseUnsigned("ff", 16);
    if (count.isErr()) { return 1; }
    let delta = parseInteger("-42", 10);
    if (delta.isErr()) { return 2; }
    println(f"count={count.unwrap()}, delta={delta.unwrap()}");
    return 0;
}
```

溢出在扫描到越界字符时报告，而不是先算出回绕值再判断，因此错误位置就是首个
无法继续累积的字节。解析结果的 `usize` 偏移与 I/O 错误码是不同错误类型，
包装成 `Result<T, i32>` 前应先决定保留哪一种。
