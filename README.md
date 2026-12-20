<p align="center"><img src="assets/xiyu-icon.png" width="108" alt="汐屿图标：深蓝底上的一道青白潮带与暖色光点"></p>
<h1 align="center">汐屿 <sub>Xiyu</sub></h1>
<p align="center"><strong>给屏幕，留一点空白。</strong><br>一枚安静、克制的 Windows 桌面灵动岛。<br>专注时陪你计时，听歌时沿边画进度；其余时间退到屏幕顶端，把桌面还给你。</p>

<p align="center">
<a href="https://github.com/TryWorld2026/xiyu/releases/download/v1.0.0-preview.11/Xiyu-Setup-v1.0.0-preview.11-x64.exe"><img src="https://img.shields.io/badge/下载-安装程序-2c56f6?style=for-the-badge&logo=windows11&logoColor=white" alt="下载 Windows 安装程序"></a>
<a href="https://github.com/TryWorld2026/xiyu/releases/download/v1.0.0-preview.11/Xiyu-v1.0.0-preview.11-windows-x64.zip"><img src="https://img.shields.io/badge/下载-免安装版-ff745b?style=for-the-badge" alt="下载免安装版"></a>
<a href="https://xiyu.tryworld.com.cn/"><img src="https://img.shields.io/badge/访问-官方网站-ffe188?style=for-the-badge&labelColor=101b45" alt="访问汐屿官方网站"></a>
</p>

<p align="center">
<a href="CHANGELOG.md"><img src="https://img.shields.io/badge/版本-1.0.0--preview.11-未签名预览-c99262" alt="版本 1.0.0-preview.11，未签名预览"></a>
<a href="docs/product-blueprint.md"><img src="https://img.shields.io/badge/平台-Windows%2010%2F11%20x64-8c9b95" alt="平台 Windows 10/11 x64"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/许可-MIT-ffc18b" alt="MIT 许可"></a>
</p>

![汐屿官网桌面端：钴蓝背景上是奶油色动态岛演绎，配有黄色大标题和下载入口](docs/images/readme/xiyu-site.jpg)

<p align="center"><sub>新版官网 <a href="https://xiyu.tryworld.com.cn/">xiyu.tryworld.com.cn</a> · 浏览器里的真实页面，不是概念稿</sub></p>

<p align="center"><img src="docs/images/readme/xiyu-site-motion.gif" width="800" alt="汐屿官网动效实录：首屏渐入，随后依次切换专注、音乐播放、等待确认、静息并回到专注，小岛随状态变色与改变形状"></p>

<p align="center"><sub>生产页面的动效实录 · 800×500 · 四种状态由真实交互切换</sub></p>

> **正在使用预览版，不是正式稳定版。** 最近公开的是 `v1.0.0-preview.11` 未签名预发布，本页的下载按钮、大小、SHA-256 与[发布页](https://github.com/TryWorld2026/xiyu/releases/tag/v1.0.0-preview.11)均已指向这一版的公开附件。主程序、安装器与适配器未做受信任的商业代码签名，Windows SmartScreen 可能提示“未知发布者”；独立签名的更新清单与商业 Authenticode 是两回事。

## 一枚岛，四种恰到好处的在场

从 preview.3 起，新安装默认是**暖象牙奶油底、深棕字和克制的陶土橙潮线**。收起后，它只是贴着屏幕顶端的一条短岛；状态到来时，才局部上色。一次只突出一个主角：**等待你决定的 Agent ＞ 专注 ＞ 媒体**。

| 此刻 | 岛屿会做什么 |
| --- | --- |
| **静息** | 奶油岛体不再描外轮廓，只留暖纸底、时间日期与天气。不闪、不催、不占视线。 |
| **专注** | 陶土橙细线贴着岛内下沿走，显示真实剩余；可选 1、25、45 分钟，暂停后继续，休息时转为橄榄绿。 |
| **听歌** | 真实封面保留原色，播放进度在岛内下沿显示。没有可信的时长或进度时，不画假百分比。 |
| **Agent 等待确认** | 只有真的需要你决定，中央才亮起菱形并标出真实来源。它不替你做主：收起层不提供“直接批准”，操作回到原生页面。运行中只显示通用状态，不把任务正文带出来。 |

它不想把所有功能同时摊在桌面上。展开时，悬停或点击小岛进入对应页面；移开后收起。原来的深色外观保留为「旧汐光（实验）」作兼容，不是新安装默认。

## 现在就可以试

**Windows 10 / 11 x64**，免费开源（MIT）。

下表是最近已公开的 `v1.0.0-preview.11`，摘要来自实际下载的公开附件，不使用发布前的本地候选摘要。

| 下载 | 适合 | 大小 | 当前 SHA-256 |
| --- | --- | --- | --- |
| **[安装程序](https://github.com/TryWorld2026/xiyu/releases/download/v1.0.0-preview.11/Xiyu-Setup-v1.0.0-preview.11-x64.exe)** | 想要桌面／开始菜单入口与卸载项 | 54,761,472 字节（约 54.8 MB） | `eb4f44b9d66d850485ef78232647db91cdfb753c8bc93d78e701913b131f3609` |
| **[免安装版](https://github.com/TryWorld2026/xiyu/releases/download/v1.0.0-preview.11/Xiyu-v1.0.0-preview.11-windows-x64.zip)** | 解压后直接运行 `xiyu.exe`，不写安装登记 | 59,715,326 字节（约 59.7 MB） | `96ed45cbf5912cfdac7f50307348341bcaa28e28488dc52b37cd986c934a1473` |

两者都在 [GitHub 预发布](https://github.com/TryWorld2026/xiyu/releases/tag/v1.0.0-preview.11)；完整摘要也见 [SHA256SUMS.txt](https://github.com/TryWorld2026/xiyu/releases/download/v1.0.0-preview.11/SHA256SUMS.txt)。这里的 SHA-256 用于核对下载完整性；应用内更新还会验证独立 Ed25519 签名清单与包内程序摘要。它们都不是商业 Authenticode 代码签名。

```powershell
# 下载后自行复算
Get-FileHash .\Xiyu-Setup-v1.0.0-preview.11-x64.exe -Algorithm SHA256
```

<p align="center"><img src="docs/images/readme/xiyu-installer-welcome.png" width="760" alt="汐屿 preview.3 安装器欢迎页：钴蓝背景、奶油色卡片与珊瑚橙主按钮"></p>

<p align="center"><sub>钴蓝、奶油、珊瑚橙属于同一个产品（图为 preview.3 时的安装器欢迎页，后续预览沿用此界面）。创建目录、安装进度与卸载仍由内嵌的原 NSIS 引擎完成。</sub></p>

### 第一次见面，很简单

1. **安装版**：运行 `Xiyu-Setup-v1.0.0-preview.11-x64.exe`。预览包未签名，请只从[本仓库发布页](https://github.com/TryWorld2026/xiyu/releases/tag/v1.0.0-preview.11)获取并核对摘要。安装器可更改位置、选择桌面快捷方式与开机启动；已有预览版安装可在备份设置与数据后运行这一版覆盖升级。
2. **免安装版**：解压整个归档，保留目录结构，双击 `xiyu.exe`。静态 C runtime，不需要另装 Visual C++ 运行库。
3. 应用把设置与记录保存在 `%APPDATA%\Daozai`（沿用早期版本的内部目录名，不代表产品名称）。想隔离试用，可先为进程设置兼容变量 `DAOZAI_DATA_DIR` 指向另一目录。改名升级不会搬动或清空已有数据。
4. 安装版从设置或 Windows 应用列表卸载；卸载会移除程序、快捷方式与启动登记，保留你的数据。新安装默认不启用吉祥物与额度环，已有选择不会被强制改回默认；天气、专注等原生功能页仍保留原有功能图标色。

<p align="center"><img src="docs/images/readme/xiyu-app-focus.png" width="454" alt="真实程序捕获：专注运行时，奶油色展开岛上显示24:59、陶土橙圆环和原生控制按钮"></p>

<p align="center"><sub>真实程序窗口捕获：专注计时进行中。它是桌面应用，不是上面官网里的网页交互演绎。</sub></p>

## 官网、安装器与产品，现在用同一种语言

产品能力没有停在旧版说明里。这一轮发布收口做了三件用户看得见的事：

- **官网重做上线。** [xiyu.tryworld.com.cn](https://xiyu.tryworld.com.cn/) 以“给屏幕，留一点空白”为核心，用钴蓝、奶油、黄油黄与珊瑚橙的编辑式版面讲清楚四种在场。字体、样式与脚本均自托管；源码不包含站内分析 SDK 或 Cookie，线上托管方 Cloudflare 会注入平台自己的 Web Analytics 探针。画面里的四个状态是可操作的网页演绎，真正截图另外标明。滚动编排、岛屿形变与状态动效都尊重 `prefers-reduced-motion`。
- **安装器换了门面。** 新安装器用同一套钴蓝与奶油色，把“欢迎 → 安装进度 → 完成”组织成一个安静的单窗口，支持键盘操作并尊重 Windows 的减少动画设置。已完成真实安装、卸载、旧版覆盖升级与数据保留验证。
- **发布与更新连成一条线。** GitHub Release 同时保存安装器、免安装包与签名的 `update.json`；推送版本标签由 Actions 构建、签名、校验附件后发布。官网 `/api/releases/latest` 从 GitHub 读取最新发布，浏览器验签后自动更新版本、大小和下载地址；不可用时保留内置下载。应用在「设置 → 关于汐屿」提供“检查更新”，默认安静检查并在正常退出时安装已就绪的更新，也可手动下载并自动重启；详见[自动更新说明](docs/auto-update.md)。
- **设置整块换成玻璃。** preview.10 把通用、外观、位置、页面管理、音乐、专注与健康、待办与置物、消息提醒、邮箱、日程、AI 额度、天气、时光岛、系统性能、无线设备、插件、关于 17 页统一到独立的钴蓝、奶油与珊瑚橙玻璃界面。浅色、深色与跟随系统保存生效；凭据、通知、插件确认、圣诞桌面专属选项与更新状态等由真实后端承载，旧「完整设置」入口不再覆盖或接续玻璃页。
- **对外界面与品牌收口。** preview.11 将设置、安装器提示、示例作者、集成文案、官网页脚和在线入口统一到汐屿或中性描述；旧品牌更新、市场索引、反馈与统计不再进入生产运行路径。许可证、第三方声明原文及内部兼容标识保留，设置布局与功能不因此删减。
- **仓库首页说人话。** 现在这个 README 先告诉你产品是什么、能看到什么、从哪里开始；历史构建记录留在 [CHANGELOG](CHANGELOG.md) 和[产品蓝图](docs/product-blueprint.md)，不删旧事实，也不让旧哈希冒充当前附件。

## 从源码开始

### 产品本体（Rust）

需要 Rust stable（MSVC x64）、Windows SDK 的 `rc.exe`、WebView2 运行时、Node.js 与 pnpm。`settings-web/` 在构建时由 `build.rs` 打包并内联进程序；缺少前端依赖时会按锁文件执行 `pnpm install --frozen-lockfile`。本次发布使用 pnpm 12.14.0。

```powershell
cargo build --locked --release --features settings-web,sdk-js,sdk-material --bin xiyu --bin daozai-codex-adapter
```

产物在 `target\release`。只需核心界面可仅启用 `--features sdk-js`。品牌图标由 `assets/brand/xiyu-icon-master.png` 经 `scripts/build-brand-assets.py` 重建。

正式打包默认要求受信任证书并依次签名，流程见[发布签名说明](docs/release-signing.md)。`scripts/package.ps1 -Unsigned` 只用于生成明确标注的未签名预览；`scripts/get-nsis.ps1` 只下载经过固定校验的工具。本仓库没有证书、私钥或签名构建物。

### 官网（Vite，原生 HTML / CSS / JavaScript）

需要 Node.js 与 npm。站点源码在 [`site/`](site/README.md)，运行时不依赖前端框架、追踪脚本或第三方 CDN。

```powershell
cd site
npm ci
npm run dev          # 本地开发，默认 127.0.0.1:5173
npm run build        # 输出 site/dist
npm run preview      # 预览构建，127.0.0.1:4174
```

页面字体是自托管的子集，许可文本随 `site/public/fonts/` 保留。`site/src/idle-data.js` 是从最终产品静息实测导出的 173 个稳态区间，图表不对数据平滑或补点；页面中的数字重点、动效与内容不替代原始验证记录。

### 安装器界面（WPF，保留已验证的 NSIS 引擎）

[`installer/shell/`](installer/shell/README.md) 只负责外观、安装位置选择与调用内嵌引擎。它需要 Windows .NET Framework 4.x（自带 `csc.exe` 与 WPF）。

```powershell
# 只验证界面：可复用已构建的引擎，无需产品二进制
.\installer\shell\build.ps1 -EnginePath <已有 installer-engine.exe>

# 完整新构建：setup.nsi 需要内嵌一个已构建产品；NSIS 3.13 路径也可由 MAKENSIS 提供
.\installer\shell\build.ps1 -AppExe .\target\release\xiyu.exe -MakeNSIS <makensis.exe>
```

默认输出到被忽略的 `target\installer-shell\Xiyu-Setup-lab.exe`。未指定编译器时，脚本从 `MAKENSIS` 环境变量、`PATH` 或标准安装目录查找 NSIS；只有缺少可用引擎时，完整新构建才需要 `-AppExe` 与编译器。界面支持 `--still` 用于静态截图，普通启动保留轻量动效；正式附件由 `v*` 标签触发的发布工作流构建。

## 已验证的部分，与还没有越过的边界

| 范围 | 实际证据 |
| --- | --- |
| **产品回归** | preview.3 收口时单线程全量 `lib` 回归：**1,792 通过、0 失败、154 忽略**。并行运行曾因合成窗口测试互扰；结论只采用隔离后的复跑。更新模块另做定向单测。 |
| **玻璃设置（preview.10）** | 分支阶段将已发布 preview.3 在隔离目录经实际界面产生的数据交给候选版读取并保存，皮肤、岛形和复开后持久化正确，其他用户文件与市场缓存保持；候选安装版逐一切换 17 页，未发现 `undefined`、占位或旧版入口，主题、确认取消与键盘聚焦激活通过。用生产 WPF 源码仅换隔离标识重编的壳完成安装、快捷方式、自启、卸载清理与用户文件保留；规范哈希成品另做启动冒烟。这些是合入主线前的隔离验收，未冒充对公开 preview.10 成品逐项复测；详见 [CHANGELOG](CHANGELOG.md)。 |
| **真实桌面** | 最终免安装程序的奶油默认、浅色设置、悬停展开、进入专注页、真实倒计时 24:59 → 24:56 → 24:54 与收起后的陶土橙剩余弧；`PrintWindow` 只抓应用自身窗口。 |
| **安装与数据** | 早期 NSIS 安装器完成隔离安装、覆盖升级、卸载与数据保留；原版 preview.2 → preview.3 升级已验证。新 WPF 界面另行做了真实安装、卸载与替换前版时的数据保留测试。 |
| **新版安装器界面** | 912×640 单窗口在 150% DPI 真实桌面上验证：键盘进入与激活、“更改…”位置选择、实时进度、安装完成后的文件/快捷方式/卸载项、卸载与用户数据保留、还原旧预览包。 |
| **有限资源观察** | 最终 preview.3 二进制在一台机器、全新隔离数据静置约 15 分钟、180 个样本全部响应；排除前 30 秒后 173 个稳态区间平均 **2.965% 单逻辑核**。这是短时单机观察，不是所有机器的性能承诺，也不是内存无泄漏认证。 |
| **官网** | 真实 Edge 桌面、平板、手机与 320 px 小屏实跑；四态键盘操作、实时时钟、专注与演示播放、动效减少模式、无脚本内容可见性、对比度与公网资源校验。 |
| **自动更新** | 签名清单的验签/篡改/错钥/版本通道单测；Workers 路由单测；真实 Edge 对官网远程验签及篡改、离线回退验收。独立目录中以真实 preview.6 归档执行替换脚本，preview.3 二进制被替换为清单摘要一致的新程序，临时文件清理；错误程序摘要被拒绝且旧程序未改动。preview.7 发布后，公网清单验签、五个视口的官网自动同步与下载摘要一致；本机由 preview.3 经真实安装器升级，程序版本与摘要正确，旧关闭设置一次性迁入自动更新并完成首次检查。preview.9 发布后，公网签名清单与官网同步到这一版；本机 preview.7 真实自动检查并下载验证过的更新包，已就绪的内嵌脚本在旧进程关闭后完成替换、登记更新并重启到摘要一致的 preview.9，缓存已清理。本次替换由验收直接启动应用落盘的脚本，不记为托盘按钮点击。 |
| **preview.10 发布核对** | GitHub Actions `50494620472` 从发布提交 `358f21b` 完成玻璃版构建、Ed25519 清单签名、草稿校验与公开预发布。下载的四个附件与 Release 摘要和 SHA256SUMS 一致；公开 `update.json` 通过站点自带验签函数，公网 API 与附件逐字节语义一致；真实无头 Edge 加载官网后由内置回退刷新为 `remote`、`v1.0.0-preview.10`、54.8 MB 安装器与 59.7 MB 免安装包。此轮未重新执行 preview.9→preview.10 的整机自动替换，也未给 preview.10 补做商业 Authenticode 签名。 |
| **preview.11 发布核对** | GitHub Actions `50620932885` 从提交 `666743c` 完成构建、签名和公开预发布。四个附件与 Release 摘要一致；本地及公网 `update.json` 通过站点自带 Ed25519 验签与可信结构检查，API 信封和下载附件一致。重新部署官网并从清空缓存的无头 Edge 加载后，版本显示 `v1.0.0-preview.11`，三个发布链接正确，新页脚生效且正文无旧品牌。本地候选另做过隔离安装/卸载、17 页与主题重启、88 项定向测试及 preview.10→preview.11 数据往返；未把本地候选的界面实测移称对公开附件的逐项复测，也未在本机替换已安装的 preview.10。 |

仍缺的：受信任的商业代码签名与公开时间戳；多活动显示器、高 DPI、独占全屏游戏、锁屏与休眠唤醒的全面现场矩阵；真实音乐、Agent 与通知的全链路实机矩阵；全皮肤长时资源与整机功耗认证。组件测试和软件光栅预览各有适用范围，不把前者说成所有场景已现场验收，也不把后者当桌面截图。完整数字、证书边界及历史记录见[产品蓝图](docs/product-blueprint.md)、[更新记录](CHANGELOG.md) 与各预览版发布说明。

## 仓库地图

| 路径 | 内容 |
| --- | --- |
| `src/` | Rust 产品核心、此刻层、原生功能页与适配器 |
| `settings-web/` | 玻璃设置的 React/TypeScript 源码、液体玻璃控件、17 页协议与内联构建 |
| `site/` | 新版官网源码、静态资源与字体，自托管构建 |
| `installer/` | NSIS 安装脚本与 `shell/` WPF 界面壳 |
| `scripts/` | 构建、打包、校验、生成品牌资产与诊断工具 |
| `docs/` | 产品蓝图、安装／使用／隐私说明、发布签名及历史记录 |
| `tests/` | 安装器、诊断包与真实进程回归脚本 |

开发前读 [CONTRIBUTING](CONTRIBUTING.md)；安全报告渠道见 [SECURITY](SECURITY.md)；日常使用、隐私与诊断包边界见[使用说明](docs/USAGE.md) 和 [PRIVACY](docs/PRIVACY.md)。

## 许可与第三方声明

汐屿的原创界面、网站、安装器与品牌资产均采用 MIT 许可。第三方图标、字体、服务标识及依赖归各自权利人所有；完整的开源许可、版权声明与组件来源随仓库的 `LICENSE` 与 `THIRD_PARTY_NOTICES.txt` 保留，并随发行包附带。`DAOZAI_*` 等名称仅作为内部兼容标识存在，不是面向用户的品牌。
