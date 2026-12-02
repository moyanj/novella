# 示例索引与复验方式

示例既帮助学习，也提供复现某条原生链路的起点。
运行前先阅读文件说明和预期退出值，不要把所有非零退出一律判为编译器故障。
以下路径相对仓库根目录。

## 仓库示例

| 文件 | 重点 | 阅读建议 |
| --- | --- | --- |
| `examples/native-main.nov` | 最小入口与进程返回 | 先完成首次编译 |
| `examples/string-literal.nov` | 字符串字面量 | 对照编码单位 |
| `examples/string-format.nov` | 格式化字符串 | 对照格式化和输出 |
| `examples/string-ops.nov` | 字符串操作 | 阅读 String API |
| `examples/generics.nov` | 泛型函数、类型和方法 | 导出 HIR 看具体实例 |
| `examples/traits.nov` | 约束、默认方法、关联类型 | 对照静态派发 |
| `examples/dyn-traits.nov` | 拥有型 dyn | 观察装箱、共享与动态调用 |
| `examples/arc-weak.nov` | weak、块退出和析构 | 核对可观察输出顺序 |
| `examples/arc-lifetime.nov` | 生命周期 | 保留返回与赋值路径 |
| `examples/arc-aggregate.nov` | 聚合中的托管字段 | 区分值复制和引用共享 |
| `examples/array-arc.nov` | 数组与托管值 | 检查元素清理 |
| `examples/novella-syntax-demo.nov` | 较广的语法展示 | 不把全语法展示等同原生验收 |

## 分层复验

```bash
novella check examples/generics.nov
novella compile examples/generics.nov --emit hir -o generics.hir.json
novella compile examples/generics.nov -O0 -o generics
./generics
```

先证明语义规则成立，再证明能生成具体 HIR，最后运行原生程序。
对生命周期示例，仅检查退出码可能不够：还需要比较析构标记、输出顺序与次数。
对数值示例，还要考虑特殊值和目标能力。

## 读取 HIR

找具体函数、明确类型、分支与所有权操作，不要期待 HIR 原样保留所有源码语法糖。
泛型模板的实例身份、lambda 的独立实体和默认参数展开都可能与源文件的视觉结构不同。
如果 HIR 仍含未定型类型，应该在前端到 HIR 的边界修正，不能交给 LLVM 猜测。

## 设计自己的实验

每次只改变一个前提，例如运行时、目标、优化级别或回调类型。
保留同一个编译器二进制和标准库快照，避免并行 worktree 之间的产物互相覆盖。
记录完整命令及结果，尤其区分编译器退出状态和被生成程序的业务退出值。

测试应围绕行为与易回归边界，不必对每个语法拼写重复构造大量同义用例。
标准库外部集成尽量用真实编译、链接与运行确认。
