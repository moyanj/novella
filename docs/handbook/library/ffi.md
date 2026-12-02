# `std:sys/ffi`：runtime 外部入口

`std:sys/ffi` 仅声明 Novella 托管 runtime 的通用入口，归入 alloc 层：分配、释放和不可恢复
终止。它不提供 `write`、POSIX API 或完整 libc 门面。标准输出由 `std:io` 提供，平台 ABI
适配集中在 `std:sys` 对应实现中。

| 声明 | 签名 | 用途 |
| --- | --- | --- |
| `novella_rt_malloc` | `(usize) -> void*` | 托管分配 |
| `novella_rt_free` | `(void*) -> void` | 释放 runtime 分配 |
| `novella_rt_abort` | `() -> void` | 中止当前程序 |

这些符号是 `extern`，调用会受 unsafe 外部调用规则约束。用户通常不需要直接使用它们；
`String`、容器和系统模块通过自己的安全接口管理其分配和释放。

## 指针与字节边界

```novella
from "std:sys/ffi" import novella_rt_malloc, novella_rt_free;

func main() -> int {
    let pointer: void* = null;
    unsafe {
        pointer = novella_rt_malloc(16);
        if (pointer == null) { return 1; }
        novella_rt_free(pointer);
    }
    return 0;
}
```

手动调用前必须确定有效大小、对齐、失败路径、分配器来源以及唯一释放责任。不能把 class
引用交给 `novella_rt_free`，也不能释放仍归托管对象所有的内部缓冲区。内嵌 NUL、文本编码和
生命周期都不是 `extern` 声明自动处理的。

若要实现外部 ABI，声明、调用约定、目标条件和链接符号必须一致。跨平台系统能力应优先
使用 `std:env`、`std:fs`、`std:net`、`std:process` 等高层模块；平台覆盖见
[实现边界](../compiler/status.md)和[unsafe 与外部接口](../reference/unsafe.md)。
