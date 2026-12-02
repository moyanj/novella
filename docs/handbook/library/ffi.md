# std:ffi：外部声明

`std:ffi` 集中保存标准库使用的外部函数声明，归入 alloc 层。
这是标准库与运行时、平台服务的边界；声明不提供函数实现，也不自动创建链接依赖。
普通文本输出优先使用 [std:io](io.md)。

## 当前接口

| 声明 | 返回值 | 可用条件 |
| --- | --- | --- |
| `novella_rt_malloc(size: usize)` | `void*` | 托管运行时入口 |
| `novella_rt_free(data: void*)` | 无结果 | 托管运行时入口 |
| `novella_rt_abort()` | 无结果 | 托管运行时入口 |
| `write(fd: i32, bytes: u8*, len: usize)` | `isize` | `target_os = "linux"` |

这些都是 `pub extern func`，调用隐含 unsafe 契约。
`@no_std` 下能否导入与调用，还取决于 managed 运行时和最终目标。
能看见声明并不等于 `--runtime none` 会为它提供实现。

## 字节输出边界

```text
from "std:ffi" import write;

func main() -> int {
    let bytes: u8[3] = [79, 75, 10];
    unsafe {
        let written = write(1, &bytes[0], 3);
        if (written != 3) { return 1; }
    }
    return 0;
}
```

此 Linux 示例写出 `OK` 和换行，检查一次调用是否写完全部字节。
它用于展示 ABI 的指针与长度边界；通用输出还要处理短写、错误和重试策略。
`std:io` 已实现自己的写出循环，业务代码无需重复这一层。

`len` 是字节数，内存必须在调用期间可读。普通 `String` 内部为 UTF-16，
不能把其存储直接交给要求 UTF-8 的外部函数。需要转换时使用
[String.writeUtf8](string.md)，并独立维护缓冲区容量与有效长度。

## 分配器与所有权

调用分配器前应明确容量、对齐和失败处理；释放前应明确指针来源与唯一释放责任。
不能把 class 引用直接交给 `novella_rt_free`，也不能手动释放仍由托管对象拥有的内部缓冲区。
运行时函数名可导入不意味着任意对象布局都是公开 ABI。

自定义外部函数时，还要保证声明类型、调用约定与链接实现匹配。
跨边界的指针有效期、对象持有关系和回调保存规则不会由一个 `extern` 关键字自动建立。
见[unsafe 与外部接口](../reference/unsafe.md)。
