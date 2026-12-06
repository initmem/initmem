<img src="../avatar.png" width="72" height="72" alt="initmem">

# initmem

无需数据库，无需额外工具。initmem 用纯 Markdown 协议为你的任何项目建立持久记忆——人类可读可改，任何 AI Agent 无感适配。

[English](../../README.md) · [官网](https://initmem.com/zh/) · [阅读协议](INITMEM.md)

## 名字的来历

initmem 由 init（初始化）和 memory（记忆）组合而成。

很多事情开始时，都没有完整的蓝图。开发者用 `git init` 初始化一个仓库，孩子铺开一张纸准备画画，我们走进超市时顺手推起一辆购物车。这些动作都很轻松，甚至不必先想好要写什么、画什么、买什么。

initmem 想提供的，就是这样一个没有门槛的记忆起点。你可以把它看作一种轻量的记忆方案、一套简单的记忆协议，或是一个基础记忆框架。

很多走得很远的事，最初都有一个这样不起眼的起点。

## 通过 Agent 接入或升级

把这句话发给能读写当前目录的 Agent。

```text
请按 https://initmem.com/zh/ 为当前工作目录接入 initmem 记忆系统。
```

<details>
<summary>完整接入提示词</summary>

```text
在当前工作目录接入 initmem 记忆系统。将 https://initmem.com/zh/INITMEM.md 下载到临时位置，核对 YAML 名称 `initmem 记忆协议` 和标题「# initmem 记忆协议」，再阅读全文。下载或校验失败时停止并说明原因。

按协议接入。检查实际加载的持久入口，沿用已有权威清单，保护已有文件和本地定制。首次接入默认使用 INITMEM.md 和 MEMORY.md，同名文件另有用途时选择空闲路径。已接入时按协议更新。

按协议在实际加载的持久入口配置查找、更新及写前写后的简明索引，并核对章节链接和清单路径。清单中已有可靠结论时，给我一个新会话里可以直接问的问题。
```

</details>

离线接入时，将[协议](INITMEM.md)和[清单模板](MEMORY.md)复制到空闲路径，按协议的「接入」一节配置入口并检查引用。 接入后直接说「更新 initmem」即可升级。

## 日常使用

- **记住约定** 「记住，读书会只有在线下聚会时才需要预订场地。」
- **新会话里问** 「这次读书会在线上办，需要订场地吗？」
- **修订约定** 「从下个月起，只有超过十人的线下聚会才订场地。记住这个变化。」
- **整理主题** 「只整理读书会的记忆。」
- **撤回一项** 「撤回刚才对订场规则的修改。」

## 发布

1. 同步两份协议的版本号和发布日期。发布 `v0.1.x` GitHub Release，标题和说明使用英文。仅手动附加两份协议：将 `docs/INITMEM.md` 命名为 `INITMEM.en.md`，将 `docs/zh/INITMEM.md` 命名为 `INITMEM.zh-CN.md`。
2. 从 `main` 手动运行 `pages.yml`。工作流校验最新 Release 的协议附件，再将它们随 `docs/` 部署到官网。
3. 核对中英文首页的版本号，并确认[英文下载](https://initmem.com/INITMEM.md)和[中文下载](https://initmem.com/zh/INITMEM.md)与对应附件逐字节一致。

## 许可协议

MIT，详见 [LICENSE](../../LICENSE)。
