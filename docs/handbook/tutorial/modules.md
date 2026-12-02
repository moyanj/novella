# 教程二：拆成可复用模块

上一章的程序可以运行，但入口同时承担计算、分类和展示。现在把规则放进一个模块，
让入口只组织输入与输出。这也是理解公开声明和导入解析的最短路径。

## 创建文件

保持 `nov.toml` 不变，在 `src/` 下新增 `statistics.nov`：

```text title="src/statistics.nov"
pub struct Summary {
    pub accepted: i32;
    pub total: i32;
}

pub unsafe func summarize(readings: i32[], length: usize) -> Summary {
    let result = Summary{ accepted: 0, total: 0 };
    let index: usize = 0;
    unsafe {
        while (index < length) {
            let value = readings[index];
            if (value >= 0) {
                result.accepted += 1;
                result.total += value;
            }
            index += 1;
        }
    }
    return result;
}
```

!!! warning "调用契约"
    调用者必须保证 `readings` 指向至少 `length` 个有效的 `i32`，且存储在调用期间可读。
    数组形参当前不携带长度，函数无法自行证明范围有效，因此声明为 `unsafe func`。
    函数体里的原始内存访问仍需显式写进 `unsafe` 块。

## 编写入口

```text title="src/main.nov"
from "statistics" import summarize;

func main() -> int {
    let readings: i32[4] = [3, -2, 4, 5];
    unsafe {
        let result = summarize(readings, 4);
        println(f"accepted={result.accepted}, total={result.total}");
    }
    return 0;
}
```

`novella build` 仍从同一个入口构建，编译器沿导入加载 `statistics.nov`。
调用者知道本地数组的长度，负责保证传递的范围在调用期间有效。
真实项目若要提供安全 API，应设计能携带并维护范围不变量的类型。

## 分清三种公开性

`Summary` 自身的 `pub` 允许模块外命名这个类型；两个字段各自的 `pub`
允许入口读取结果；`summarize` 的 `pub` 允许具名导入函数。
公开类型并不会自动让所有成员变成公开成员。

相邻文件导入写 `"statistics"`，不写 `"./statistics"`。
需要父目录时使用 `super:`，需要项目根时使用 `@:`。
模块路径与 Shell 文件路径不同，详见[模块参考](../reference/modules.md)。

## 怎样继续拆分

先以职责边界拆文件：统计规则、领域类型和展示各有清楚入口。
不要为了文件变短而让几个模块相互依赖，也不要让每个调用者复制相同的长度检查。
如果一个模块要求原始内存前提，模块文档应写明谁建立、谁维护、什么时候失效。

下一章回到安全的对象代码，学习[值与共享状态](objects.md)。
