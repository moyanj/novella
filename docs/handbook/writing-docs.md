# 文档维护

文档站使用 MkDocs 与 Material 主题。构建依赖由仓库根目录的 `pyproject.toml` 和
`uv.lock` 管理；它是独立的文档环境，不改变 Rust 编译器依赖。

## 本地运行

首次准备和后续运行均在仓库根目录进行：

```bash
uv venv
uv sync --locked
just docs-serve
```

打开 `http://127.0.0.1:8000`。保存 Markdown、模板或样式后，开发服务器会重建。
没有 `just` 时可直接执行 `uv run --locked mkdocs serve`。

严格构建：

```bash
just docs-build
```

静态产物位于 `site/`，不纳入版本控制。构建会将缺失页面、未纳入导航的文件、
失效站内链接及锚点作为警告，并在严格模式下失败。

## 文件分工

| 路径 | 用途 |
| --- | --- |
| `mkdocs.yml` | 导航、主题、搜索与链接检查 |
| `docs/handbook/` | 新的中文手册，只构建此目录 |
| `docs/handbook/assets/` | 站点标识与样式 |
| `docs/overrides/home.html` | 首页模板 |
| `docs/*.md`、`docs/reports/` | 既有设计稿、交接文档和分析快照 |

新增页面必须同时加入 `mkdocs.yml` 的导航。站内链接使用相对 `.md` 路径，
不要硬编码部署域名或 `site/` 产物路径。没有设置固定 `site_url`，可部署到自有域名或子路径。
站外仓库链接不属于离线资料，也不由站内链接检查验证其远端可用性。

## 内容规则

1. 示例先与当前源码核对，再通过相应的 `check`、HIR 或原生执行验证。
2. 明确区分已实现能力、受限组合和设计目标，避免从旧技能或路线图推断状态。
3. Novella 代码块使用 `text`；不套用 TypeScript 着色器冒充准确语法高亮。
4. 解释命令的执行目录、产物和预期结果；需要外部启动文件的示例写明前提。
5. 发布前检查桌面与移动布局，以及浅色、深色、中文搜索、复制代码和键盘焦点。

中文搜索由 `jieba` 分词；字体使用本机字体栈，不请求 Google Fonts。
浏览器应通过 HTTP 访问站点，以便搜索索引正确加载。

## 信息架构参考

本手册参考三个语言官方文档的分工，再按 Novella 当前实现组织内容：

| 参考 | 借鉴的组织方式 | 在本站的位置 |
| --- | --- | --- |
| [Python 文档](https://docs.python.org/3/) | 教程、语言参考与库参考分别阅读 | 教程 / 语言参考 / 标准库 |
| [The Rust Programming Language](https://doc.rust-lang.org/book/) 与 [Reference](https://doc.rust-lang.org/reference/) | 连续学习路径与规则查询分开，明确内存边界 | 连续教程 / 对象与内存 / unsafe |
| [Go 文档](https://go.dev/doc/) | 学习、工程使用与参考资料有独立入口 | 项目配置 / 工具链 / 诊断与排错 |

这些站点用于参考阅读结构，不能作为 Novella 语言行为的证据。
接口签名以 `std/` 为准，规则以对应编译阶段为准，完整程序要实际编译运行。
新增能力时同步更新参考页、教程与实现边界，避免只在首页增加一句宣传。

## 从旧命令迁移

原 `just book` 与 `just book-serve` 现为 MkDocs 的兼容入口，分别映射到
`docs-build` 与 `docs-serve`。不再依赖 mdBook 的 `SUMMARY.md`；
预览端口改为 `8000`，产物目录改为仓库根 `site/`。
现有设计文档没有搬迁，继续保留原仓库路径。
