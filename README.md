<p align="center"><img src="assets/xiyu-icon.png" width="112" alt="汐屿图标：深蓝底上的一道青白潮带与暖色光点"></p>

# 汐屿 · Xiyu

**此刻有潮汐。** 一款以原创「汐光 / 潮线 / 此刻层」为体验核心的 Windows 桌面灵动岛。

[![版本](https://img.shields.io/badge/版本-0.8.0-58d5df)](CHANGELOG.md) [![平台](https://img.shields.io/badge/平台-Windows%2010%2F11%20x64-1f6f8b)](docs/product-blueprint.md) [![许可](https://img.shields.io/badge/许可-MIT-ffc18b)](LICENSE)

> **v0.8.0 自有品牌预览版。** 汐屿基于岛仔 Daozai v0.6.77（MIT）演化。上游版权、许可与第三方声明全部保留；汐屿不是上游官方发布，也不代表上游作者为汐屿背书。本版是自有品牌的可运行预览，不是最终 v1.0 安装版。

私有源码仓库：[TryWorld2026/xiyu](https://github.com/TryWorld2026/xiyu)。可运行预览归档、SHA-256 与发布边界见 [v0.8.0 预发布](https://github.com/TryWorld2026/xiyu/releases/tag/v0.8.0)。

## 这一刻，不再堆满控件

收起时，汐屿是一条贴着屏幕顶部的墨蓝釉面小岛。底缘的一道潮线沿真实轮廓流动，告诉你此刻正在发生什么：

| 此刻 | 你会看到 | 点击潮线 |
| --- | --- | --- |
| 静息 | 暗静水位线与钟点 | 悬停照常展开 |
| 专注 | 冷青弧线随真实剩余时间退潮；休息时转为暖琥珀 | 打开专注页 |
| 音乐 | 沿真实播放比例前进，冷色取自正在播放的封面；没有可信进度时不画假进度 | 打开音乐页 |
| Agent 等待确认 | 底部固定暖琥珀光段；提交中为流动的琥珀光，失败为玫红定段 | 打开对应的原生任务页 |
| Agent 正在运行 | 冷青不定光沿轮廓巡游，不伪造百分比 | 有对应原生页时可点击进入 |

一次只突出一个主角，优先级为 **等待你决定的 Agent ＞ 专注 ＞ 媒体**。待确认卡只显示真实来源；运行中的 Codex 只显示通用状态，不把任务正文带到收起层。收起态不提供“直接批准”按钮，所有操作仍回到原生页面完成。

汐光不是另一张换色皮：冷暖釉面、轮廓潮线、动态语义配色与「此刻」纯 Rust 仲裁都属于汐屿自己的实现。其余原有皮肤与功能保留。

## v0.8.0：从内到外叫汐屿

- **自有图标与程序名**：新的深蓝潮带图标用于可执行文件、窗口、托盘、设置页与首次欢迎卡；主程序为 `xiyu.exe`，版本资源为 `0.8.0`。
- **统一的运行界面**：窗口标题、托盘菜单与提示、设置 / 关于页、通知、错误报告和诊断入口中的产品名统一为「汐屿」。运行界面不再显示上游作者收款入口，但保留 MIT 署名与上游许可文本。
- **首次见面与旧配置接管**：旧版 `%APPDATA%\Daozai` 用户无需重装配置；升级前先把原设置备份到数据目录的 `brand-migration`，已有皮肤、页面、凭据引用与数据保留。新安装显示一次欢迎卡，开始使用后本次运行不再打扰；备份写入失败时不改写原设置，下次启动重试。
- **安全边界**：保留 `DAOZAI_DATA_DIR`、旧数据目录、内部适配器名称和登录启动值以兼容已有安装。汐屿关闭上游更新通道，不会把上游更新装进自有品牌。
- **配套脚本**：安装、卸载、更新与打包脚本同步改用汐屿名称；安装器识别旧版岛仔的互斥量与自启动项，避免两个进程争用同一启动值。

## 立即运行

Windows 10 / 11 x64。发布归档中的程序为静态 CRT 构建，不要求另装 Visual C++ 运行库。

1. 解压整个归档，保留目录结构。
2. 双击 `launch-preview.cmd`。它在 `data` 子目录创建隔离的预览数据，不触碰你现有的岛仔配置。
3. 若要让汐屿接管已有配置，直接运行 `xiyu.exe` 即可。也可以手动设置 `DAOZAI_DATA_DIR` 指定数据目录。

默认从 **汐光** 开始：悬停顶部小岛展开；点击收起的潮线进入当前主角的原生页面；移出后收起。新安装默认不开吉祥物与额度环，已有配置不会被强制改回默认。可在设置中更换皮肤、页面与组件。

> 预览构建未做商业代码签名，Windows SmartScreen 可能提示未知发布者。归档中的诊断工具 `daozai-codex-adapter.exe` 是保留旧内部名称的兼容组件，不是第二个产品入口。

## 从源码构建

需要 Rust 工具链（stable，MSVC x64）、Windows SDK 的 `rc.exe` 与 WebView2 运行环境。

```powershell
cargo build --locked --release --features sdk-js,sdk-material --bin xiyu --bin daozai-codex-adapter
```

产物位于 Cargo 的 `release` 目录。若只需要核心界面，可仅启用 `--features sdk-js`。打包脚本 `scripts/package.ps1` 还支持 NSIS 安装器；v0.8.0 的便携归档不依赖 NSIS。图标可从 `assets/brand/xiyu-icon-master.png` 经 `scripts/build-brand-assets.py` 重建。

## 已验证与仍未完成

本预览已有自动化证据：此刻层仲裁、真实媒体 / 专注 / Codex 状态接入、点击到原生页、汐光配色线程隔离、玻璃透镜启动护栏、首次迁移与品牌文案单测。详细测试数字、构建校验和与实机冒烟结果记录在蓝图 §11 与交付说明中，不把离线软件光栅预览当作实机截图。

仍未完成：多来源长时间循环的完整仲裁矩阵、多屏 / 高 DPI / 全屏避让的现场验收、长时功耗实测、签名与正式 v1.0 安装器验收。沿用的部分上游详细文档、示例图片和兼容标识仍可能保留旧名，不应把它们当作汐屿自有品牌素材。

## 上游、许可与致谢

- 上游：[岛仔 Daozai](https://github.com/Renly1994/xiaotang-daozai)，Copyright © 2026 小唐的Token and Daozai contributors，MIT License。
- 汐屿保留上游 `LICENSE` 与 `THIRD_PARTY_NOTICES.txt`，并在此基础上增加自有品牌资产与实现。第三方图标、服务标识及依赖仍归各自权利人所有。
- 产品取舍与已完成边界见[产品蓝图](docs/product-blueprint.md)，变更见 [CHANGELOG](CHANGELOG.md)。参与开发、报告问题或报告安全问题请先读 [CONTRIBUTING](CONTRIBUTING.md) 与 [SECURITY](SECURITY.md)。
