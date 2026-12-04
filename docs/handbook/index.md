---
template: home.html
hide:
  - navigation
  - toc
---

## 从这里，读懂 Novella

<div class="reading-paths" markdown>

<section markdown>

### 01 / 动手写

从编译器安装开始，通过读数统计、模块拆分、对象和行为抽象，连续写完一个小程序。

[安装与第一个程序 →](getting-started.md)

</section>
<section markdown>

### 02 / 理解语言

按词法、类型、表达式、控制流和模块查规则，再深入生命周期、泛型和动态派发。

[阅读语言手册 →](language/basics.md)

</section>
<section markdown>

### 03 / 走近机器

选择目标、导出中间表示，理解原生编译的每一步。

[探索工具链 →](tooling/cli.md)

</section>
</div>

## 按问题查阅

| 你现在想做什么 | 阅读入口 |
| --- | --- |
| 跟着完整示例学习 | [处理一组读数](tutorial/readings.md) · [拆成模块](tutorial/modules.md) · [值与共享状态](tutorial/objects.md) · [行为抽象](tutorial/abstraction.md) |
| 确认一条语言规则 | [类型与转换](reference/types.md) · [表达式](reference/expressions.md) · [函数](reference/functions.md) · [异常](reference/exceptions.md) · [unsafe](reference/unsafe.md) |
| 查询标准库接口 | [字符串](library/string.md) · [容器](library/collections.md) · [输出](library/io.md) · [系统](library/system.md) · [数学](library/math.md) · [内存](library/mem.md) · [算法](library/algorithm.md) |
| 配置或排查项目 | [项目配置](tooling/configuration.md) · [缓存](tooling/cache.md) · [诊断与排错](tooling/troubleshooting.md) |
| 从已有经验迁移 | [Python / Rust / Go / TypeScript 对照](appendix/migration.md) · [术语表](appendix/glossary.md) |

## 先理解三个约定

| 约定 | 写代码时意味着什么 |
| --- | --- |
| `class` 是引用，`struct` 是值 | 对象共享由 ARC 管理，值复制保留独立内容；值中的托管字段仍需维护所有权 |
| 原始内存操作写进 `unsafe` | 取址与解引用有不同要求；调用 `unsafe func`、`extern func` 也需要显式不安全上下文 |
| 检查与原生编译分阶段 | `check` 通过只证明静态规则成立；生成 HIR、机器码与链接还各有边界 |

!!! note "以实现为准"
    这份手册面向当前仓库，示例与编译器实现相互核对。旧设计稿和路线图包含历史状态；
    遇到差异，先查[实现边界](compiler/status.md)，再用当前版本复验。

<div class="home-colophon">NOVELLA / 中文手册 <span>源码 → 类型 → 原生代码</span></div>
