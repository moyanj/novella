# 编辑器

VS Code 扩展通过 `novella-lsp` 提供语言服务。冷启动词法高亮使用 lexer 声明生成的
TextMate 语法，常驻语义 token 由语言服务器提供。

## 构建与连接

在仓库根目录执行：

```bash
just lsp-build
just lsp-pack
```

扩展包位于 `editors/vscode/`，在 VS Code 中使用“从 VSIX 安装”选择生成的文件。
将配置中的 `novella.lsp.path` 设为构建后语言服务器的绝对路径：

```json
{
  "novella.lsp.path": "/absolute/path/to/novella/target/release/novella-lsp"
}
```

扩展依赖使用 `pnpm`，`lsp-pack` 会安装依赖并打包。
构建新服务器后，可在命令面板执行“Novella: 重启语言服务器”。

## 排查语言服务

1. 在 VS Code 输出面板选择 `Novella Language Server`，查看启动与诊断日志。
2. 核对路径指向实际二进制，而不是源码目录。
3. 高亮异常时确认 `editor.semanticHighlighting.enabled` 未被关闭。
4. 用 CLI `check` 复验同一个入口，区分源码问题和编辑器配置问题。

`novella-lsp` 无参数启动会等待 stdio 协议输入，这不是挂起故障。
stdout 专用于 `Content-Length` 协议帧；日志只能写 stderr。
开发扩展或服务器时不要向 stdout 添加调试输出。
