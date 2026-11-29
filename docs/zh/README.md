# initmem

用 Markdown 保存、查找和修订记忆。多个 agent 可以通过各自的持久入口，共同维护一份清单。

[复制中文接入提示词](https://initmem.com/zh/) · [阅读协议](INITMEM.md) · [清单模板](MEMORY.md) · [English](../../README.md)

将提示词粘贴给可以读取目标目录的 agent。离线接入时，复制协议和清单模板，在持久入口链接这两个文件。

## 可选 CLI

使用 Rust 1.84 或更高版本执行 `cargo build --release --offline` 构建。运行 `target/release/initmem --help` 查看选项（支持 `-y`/`--yes` 跳过确认与 `-V`/`--version`）。初始化器会先预览变更、请求确认，并在改写前将已有待改文件备份到 `.initmem/backups/`；它使用 `AGENTS.md` 作为记忆清单并安装受管协议块。

## 发布

GitHub Pages 直接从 `main` 分支的 `docs` 目录提供服务。英文页面与协议位于 `docs/` 根目录，中文文件位于 `docs/zh/`。请直接就地编辑协议文件，使页面下载与 CLI 内置的英文协议保持同一来源。

## 许可协议

MIT，详见 [LICENSE](../../LICENSE)。
