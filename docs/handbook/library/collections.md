# 容器：`std:collections/*`

容器模块属于 alloc 层，需要托管运行时。五个类型共享同一组约定：越界读取返回
`Option`/`false`，不中断进程；容量按几何级数增长；元素随容器析构释放。
没有通用迭代器协议，遍历按 `length()` 与 `get(index)` 进行。

## `Vector<T>`

安全可增长序列，支持下标读写、中点插入与删除。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `length()` / `capacity()` | `usize` | 元素数与已分配容量 |
| `isEmpty()` | `boolean` | 是否为空 |
| `reserve(additional)` | 无 | 保证还能容纳 `additional` 个元素；分配失败中止 |
| `push(value)` | 无 | 尾部追加 |
| `get(index)` | `Option<T>` | 越界返回 `None` |
| `set(index, value)` | `boolean` | 越界返回 `false`，不修改 |
| `pop()` | `Option<T>` | 移除并返回尾部元素 |
| `insert(index, value)` | `boolean` | `index <= length()` 时插入并后移，越界返回 `false` |
| `remove(index)` | `Option<T>` | 移除并前移后续元素，越界返回 `None` |
| `clear()` / `reverse()` | 无 | 清空或原地反转 |
| `extend(other)` | 无 | 追加另一个向量的元素；允许 `extend(this)` |
| `clone()` | `Vector<T>` | 浅复制元素序列，元素本身按值/引用语义复制 |

每个元素占用一个 `Option` 载荷，`push` 会为元素单独分配一次；这允许 `T` 没有默认值，
代价是每个元素多一次分配。缓冲区分摊扩容成本，`get` / `set` 为 O(1)，
`insert` / `remove` 为 O(n) 元素搬移。

```text
from "std:collections/vector" import Vector;

func main() -> int {
    let values = new Vector<i32>();
    values.push(3);
    values.push(5);
    values.insert(1, 4);
    values.reverse();
    println(f"len={values.length()}, first={values.get(0).unwrap()}");
    return 0;
}
```

## `Map<K, V>`

分离链哈希表。哈希与相等函数由调用方提供：相等的键必须产生相同哈希，
否则同一键可能落在不同桶中而查找失败。模块不读取键的字段，也不提供默认哈希。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `new Map<K, V>(hash, equal)` | `Map<K, V>` | `hash: func (K) -> u64`，`equal: func (K, K) -> boolean` |
| `length()` / `isEmpty()` | `usize` / `boolean` | 键值对数量 |
| `get(key)` / `containsKey(key)` | `Option<V>` / `boolean` | 按哈希与相等查找 |
| `insert(key, value)` | `Option<V>` | 新键返回 `None`；已有键替换值并返回旧值 |
| `remove(key)` | `Option<V>` | 删除并返回旧值 |
| `keys()` / `values()` | `Vector<K>` / `Vector<V>` | 生成快照，不保持插入顺序 |
| `clear()` | 无 | 逐节点断开链接后释放桶数组 |

桶数组从 8 开始，装载超过四分之三时翻倍并重新分配。析构先断链再释放，
避免大量碰撞时由 ARC 递归析构耗尽调用栈。

```text
from "std:alloc/string" import String;
from "std:collections/map" import Map;
from "std:core/hash" import text;

func hashText(value: String) -> u64 { return text(value); }
func sameText(left: String, right: String) -> boolean { return left.equals(right); }

func main() -> int {
    let counts = new Map<String, i32>(hashText, sameText);
    let key = String.fromLiteral("alpha");
    counts.insert(key, 1);
    let previous = counts.insert(key, 2);
    println(f"previous={previous.unwrap()}, size={counts.length()}");
    return 0;
}
```

`std:core/hash` 的 `text` 是 FNV-1a，适合非对抗性数据；输入可能由外部控制时，
需要自行选择抗碰撞的哈希，否则最坏情况会退化为长链。

## `Set<T>`

以 `Map<T, boolean>` 实现的集合，哈希与相等参数含义相同。
`insert` 返回是否新增，`remove` 返回是否存在；`values()` 返回无序快照。

```text
from "std:alloc/string" import String;
from "std:collections/set" import Set;
from "std:core/hash" import text;

func hashText(value: String) -> u64 { return text(value); }
func sameText(left: String, right: String) -> boolean { return left.equals(right); }

func main() -> int {
    let seen = new Set<String>(hashText, sameText);
    let added = seen.insert(String.fromLiteral("alpha"));
    let repeated = seen.insert(String.fromLiteral("alpha"));
    println(f"added={added}, repeated={repeated}, size={seen.length()}");
    return 0;
}
```

`added` 为 `true`，`repeated` 为 `false`。集合只保存一次键，
重复插入的键值本身弃用，不替换既有元素。

## `Deque<T>`

环形缓冲区双端队列，首尾插入与删除摊还 O(1)。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `length()` / `isEmpty()` | `usize` / `boolean` | 元素数量 |
| `get(index)` | `Option<T>` | `0` 为队首，越界返回 `None` |
| `pushBack(value)` / `pushFront(value)` | 无 | 尾部或头部插入 |
| `popFront()` / `popBack()` | `Option<T>` | 从对应端取出，空队列返回 `None` |
| `clear()` | 无 | 清空并复位环形游标 |

空间不足时按当前元素数的两倍重建缓冲区并复位头指针；元素下标经过环绕换算，
调用方不接触内部槽位。

## `Heap<T>`

二叉最小堆。构造时提供 `compare: func (T, T) -> i32`，返回负值表示左参数应更早出堆：
升序比较器得到最小堆，反向比较器得到最大堆。

| 接口 | 返回 | 说明 |
| --- | --- | --- |
| `new Heap<T>(compare)` | `Heap<T>` | 绑定比较器 |
| `length()` / `isEmpty()` | `usize` / `boolean` | 元素数量 |
| `peek()` | `Option<T>` | 查看堆顶，空堆返回 `None` |
| `push(value)` / `pop()` | 无 / `Option<T>` | 上滤插入；弹出堆顶并下滤恢复堆序 |
| `clear()` | 无 | 清空元素，保留比较器 |

```text
from "std:collections/heap" import Heap;

func ascending(left: i32, right: i32) -> i32 { return left - right; }

func main() -> int {
    let heap = new Heap<i32>(ascending);
    heap.push(7);
    heap.push(2);
    heap.push(5);
    println(f"min={heap.peek().unwrap()}");
    return 0;
}
```

比较器应满足全序；`left - right` 在差值超出 `i32` 范围时会溢出，
跨度大时改用显式三路比较。`clone` 逐元素复制：`class` 元素共享同一对象，
`struct` 元素按值复制，与语言的对象/值语义一致。
