# 教程一：处理一组读数

本教程从一个完整程序出发，逐步学习函数、数组、循环、条件和输出。
先完成[安装与第一个程序](../getting-started.md)，在 `hello/src/main.nov` 中编写代码。
后续教程会把计算拆到模块，再介绍对象与泛型。

## 先定义问题

我们收到一组整数读数，只把非负值计入统计。程序输出有效读数之和，并根据阈值给出描述。
这里先使用固定数组，不引入文件输入或动态容器；这些不能因为其他语言常见就假定 Novella 已提供。

把“判断是否有效”写成函数，让循环只负责组织流程：

```text
func isValid(value: i32) -> boolean {
    return value >= 0;
}

func classify(total: i32) -> String {
    if (total >= 10) {
        return "high";
    } elif (total > 0) {
        return "normal";
    } else {
        return "empty";
    }
}

func main() -> int {
    let readings: i32[4] = [3, -2, 4, 5];
    let total: i32 = 0;
    let accepted: i32 = 0;
    for (reading in readings) {
        if (not isValid(reading)) { continue; }
        total += reading;
        accepted += 1;
    }
    println(f"accepted={accepted}, total={total}");
    println(classify(total));
    return 0;
}
```

运行 `novella build` 后执行 `./target/hello`。第一行显示计数和累计值，第二行显示 `high`。
`main` 返回 `0` 表示这个程序自身正常完成；业务结果通过标准输出表达。

## 顺着数据流读

`i32[4]` 表示包含四个 `i32` 的定长数组；`T[]` 仅用于数组形参。每次迭代得到一个元素，先调用 `isValid`，
无效则通过 `continue` 跳过本轮累加。有效元素更新 `total` 和 `accepted`。
循环结束后才调用 `classify`，因此分类只发生一次。

`not` 与 `!` 都可表达逻辑否定，但输入必须是布尔表达式。
不要直接写 `if (total)`：整数不是自动转换的布尔值。`println` 接收字符串，
格式化字符串把整数转换为文本，无需依赖隐式数字打印。

## 为什么写类型

`let total = 0` 可以使用推导；本教程显式写 `i32`，让累加器和数组元素的关系可见。
当需求超出该整数类型的范围时，应该同时调整读数、函数签名和累加器，
不能只把一个局部变量改成 `i64` 后期待混合位宽运算自动成立。

`classify` 返回 `String`，每个可达分支都返回相同类型。漏写某条返回路径时，
应修正控制流，而不是在调用点猜测一个默认结果。

## 动手修改

1. 将读数全部改成负数，观察计数、总和与分类。
2. 将筛选条件改成“非负且不超过上界”，用 `and` 连接两个比较。
3. 在循环中加入提前结束条件，比较 `break` 与 `continue` 的行为。
4. 将数组元素和计算改为 `i64`，同步函数签名，检查类型错误出现在哪里。

下一章将计算逻辑从入口移出，见[教程二：拆成模块](modules.md)。
