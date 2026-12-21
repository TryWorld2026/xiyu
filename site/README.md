# 汐屿 XIYU 1.0 · 官网正式版

> 暗色 Payathon 底版 · 原生动效保留 · 汐屿品牌与内容重写 · 站内下载中心

- **线上官网**：<https://xiyu.tryworld.com.cn/> · 已由 Cloudflare `xiyu-site` 发布，当前版本 `0a959ee1-cd64-4126-92ec-00bb2b71ad85`
- **本地预览**：<http://127.0.0.1:8792/>（保留完整离线站；断网也能打开页面与体验交互）
- **一键启动**：双击 [`一键启动.cmd`](一键启动.cmd)，或运行 `python tools\serve.py --open`
- **效果总览**：[桌面版](verification/preview-desktop.jpg) · [移动版](verification/preview-mobile.jpg)
- **浏览器验收**：本地回归 **39 / 39**，公网真实域名发布后验收 **18 / 18**，全部通过；见 [`本地报告`](verification/verification_report.json) 与 [`线上报告`](verification/production/live-production-report.json)
- **最终归档**：`dist\xiyu-official-site-v1.0.zip`，排除草稿、旧稿备份与压缩包自身

---

## 01 · 这次改写的方向

这稿不是另起炉灶的“奶油色小岛风”官网，也不是把旧官网换一张皮。

**底子直接来自已经逆向复刻好的 Payathon 2026 暗色舞台。** 保留炭黑底、玻璃胶囊导航、巨大的银橙渐变字标、ASCII 首屏动力场、黑金色滚动物料与明暗段落节奏；只替换成汐屿自己的品牌、文案、产品界面与交互主线。旧官网的配色、版式与营销结构不参与这稿设计。

随后按“**本地站就是官网页，不再外链旧官网**”定稿：

| 场景 | 最终行为 |
| --- | --- |
| 顶栏、侧目录、首屏 CTA、正文、页脚 | 只做站内锚点滚动，不打开旧官网 |
| 首屏「立即下载」 | 滚到本页「获取汐屿」暖色下载终章 |
| 暖色终章与收束 CTA「获取汐屿」 | 在本页打开原生 `<dialog>` 发布中心，选安装版或免安装版 |
| 发布中心里的安装包、免安装包、校验清单 | 只有这三类真实附件链接才指向汐屿 GitHub Releases；由用户主动点击后离开本页，新标签打开 |
| 手机菜单 / 下载中心 | 真实触摸可点，弹窗内独立滚动，关闭后归还焦点、解除滚动锁 |

页面内不再出现旧官网域名、旧官网按钮、“去旧官网下载”或赛事报名残留。隐藏的原 Payathon DOM 中即使还有不可达的旧锚点，也不会显示，更不进入键盘顺序或点击路径。

---

## 02 · 汐屿是什么，这稿怎样讲清楚

汐屿 XIYU 是一款给 Windows 桌面做的轻提问式灵动岛应用：不是往屏幕上再加一块吵闹的通知中心，而是在安静的时刻只留一点日期、天气或音乐；需要专注时，用一圈克制的暖色告诉你还剩多少时间；只有真正需要你决定时，才亮起确认提示。

本页沿用汐屿官方产品语汇与素材，并把叙事落成可体验的网页：

1. **原引擎首屏 — XIYU 1.0**：保留原 Payathon 首屏的实时粒子、ASCII 场景、滚动固定与渐隐，不是拿一张静态截图充数。银橙字标、品牌主张「给屏幕，留一点空白。」、Windows · 免费开源证明、双按钮与手写终端 `xiyu --now` 逐行演绎属于汐屿。
2. **四种此刻 — 互动舞台**：静息 / 专注 / 听歌 / 待确认四个标签与自动轮播。静息是暖象牙小岛；专注是带真实倒计时的朱砂进度环；听歌保留封面本身颜色，沿底边显示真实进度；待确认只在需要决定时亮起中央菱形，并标明消息来源。
3. **克制的地方 — 设计观**：从密不透风的通知，到恰好出现的一圈「此刻」。深色编辑式三条索引说明「只留下此刻需要的信息」「用材质与颜色说明状态」「重要的事情不必更大声」。
4. **真实样子 — 产品画廊**：四张最新官方素材在暗色 bento 中保持原比例解码——专注画面、静息条、玻璃设置窗口、应用图形标。它们与上面实时交互演绎是两回事，页面说明也保持这一点。
5. **使用节奏 — 四步**：安装后先用默认外观 / 用三种方式唤起 / 专注时看一圈进度 / 不合适就关掉或卸载。文案克制、反焦虑。
6. **设计原则 — 冷暖对照**：从暗色进入暖象牙材质区，以「留给真正需要你的事」收束，随后展示克制 / 真实 / 清晰 / 尊重四条原则。
7. **暖色下载终章**：大字「把屏幕，留白一点。」、小岛在磨砂窗口里的视觉示意、Windows 10/11 x64、免费开源证明与本页「获取汐屿」入口；顶栏进入暖区后自动切换奶油磨砂与深可可文字。
8. **暗色收束 + 专属页脚**：小岛图形、品牌句子、站内导航、当前版本与校验信息，完整替代原赛事页尾。

### 交互演绎的边界

- 四种此刻是**官网的网页交互演绎**，不是实际读取你的桌面通知。静息时间与专注倒计时真实运行，定时到点会结束；听歌切歌与进度真实变化，但演示没有音频；天气与 Agent 场景为界面示意，不连接真实账号、系统服务或消息源。
- 发布中心里的版本、文件名、体积与 SHA-256 是真实的官方发布信息；本工程不打包、不重新签名、不伪造安装包。没有网络时官网仍可打开，实际取安装包需联网访问 GitHub Releases。

---

## 03 · “最新版”的取材依据

本稿对“最新版”的验证取自本机 `D:\codingXM\灵动岛\tide` 的官方产品源码、文档与真实界面素材；没有拿已被替换的旧版深色截图或旧站文案充当当前产品。

| 项目 | 取材时确认的事实 |
| --- | --- |
| 版本 | `Cargo.toml version = "1.0.0-preview.11"`；变更记录更新到 2026-12-20 |
| 渠道 | 公开预览 · 未签名 · 免费开源，MIT Open Source |
| 平台 | Windows 10 / 11 x64 |
| 官方字体 | `Xiyu Display`、`Xiyu Sans`，随站内 `official/fonts` 提供并保留 OFL / Noto / smiley 等授权文件 |
| 默认产品体验 | 暖象牙纸感小岛、克制朱砂线、保留封面本色；四种状态按“真实信息、恰好出现”原则演绎 |
| 真实应用画面 | `official/assets` 内四张官方 PNG：专注实拍、静息条、设置窗口、品牌应用图形 |

发布中心展示的两个真实附件（均由 [`official/release-data.js`](official/release-data.js) 提供）：

| 附件 | 文件名 | 大小 | SHA-256 |
| --- | --- | --- | --- |
| 安装版 | `Xiyu-Setup-v1.0.0-preview.11-x64.exe` | 54,761,472 字节（54.8 MB） | `eb4f44b9d66d850485ef78232647db91cdfb753c8bc93d78e701913b131f3609` |
| 免安装版 | `Xiyu-v1.0.0-preview.11-windows-x64.zip` | 59,715,326 字节（59.7 MB） | `96ed45cbf5912cfdac7f50307348341bcaa28e28488dc52b37cd986c934a1473` |

版本以后更新时，只需替换 [`official/release-data.js`](official/release-data.js) 中的版本、文件名、大小、链接与校验值，并同步更新验收脚本里的发布契约。页面不在运行时请求任何更新接口。

---

## 04 · 最终验收：本地 39 / 39 + 线上 18 / 18

本地正式验收时间为 **2026-12-21 11:20（Asia/Shanghai）**，浏览器 Edge 159.0.4402.72，用时约 60 秒。真实鼠标点击、键盘按键、触摸点击、原生弹窗与浏览器截图取证；不是静态 HTML 字符串自检。

| 范围 | 通过内容 |
| --- | --- |
| 桌面身份与旧稿清理 D01–D05 | 标题 / 描述 / 主题色改为汐屿；XIYU 1.0 首屏、双行中文主陈述、原粒子动力引擎在跑、自写 `xiyu --now` 终端；赛事标题、原侧栏与旧页脚不可见 |
| 导航与视觉节奏 D06–D09 | CTA 实际点击滚动到暖色终章；顶栏自动变奶油磨砂；自建侧目录滚动后显现，点击可跳四种此刻并同步 active |
| 四种此刻 D10–D14 | 静息、专注、听歌、待确认逐个真实点击并核对小岛状态；专注倒计时在走；ArrowRight 键盘漫游正确移动选中项与焦点 |
| 内容重写 D15–D20 | 三条设计索引、四张官方图片均解码且等比例、四步使用节奏、四条原则、暖色终章背景与站内获取入口、暗色收束完整 |
| 官网页脚与下载中心 D21、D23–D25 | 专属页脚只有站内导航 / 版本 / 校验；可见普通链接全为 `#` 锚点。点「获取汐屿」打开真实 `<dialog>`：标题、渐变材质、安装版自动聚焦、两卡内容、可展开的两个 SHA-256、校验清单链接、零横向溢出；Esc 关闭、解除滚动锁、焦点回到原按钮 |
| 桌面运行时 D22 | 页面异常、控制台错误、失败请求、HTTP 错误全部为 0；没有第三方运行时请求 |
| 移动端 M01–M11 | 390px 视口宽 = 文档宽；首屏文字 / 证明 / CTA 互不相叠；汉堡菜单真实展开、五入口、点选后收起并滚动。四种状态均完整落在舞台与视口；专注真实走动；官方图片懒加载全部解码；浅色顶栏、品牌页脚正常。站内下载中心可触摸打开、自动聚焦、内容全宽不溢出、底部可滚动触达，并能关闭归还焦点 |
| 移动端运行时 M09 | 同样零页面异常、零失败请求、零第三方运行时请求 |

取证文件：

- [`verification/verification_report.json`](verification/verification_report.json)：39 项布尔结果、截图索引、运行时计数、校验值与完整验收结论。
- [`verification/verification_console.txt`](verification/verification_console.txt)：正式验收原始控制台输出。
- [`verification/preview-desktop.jpg`](verification/preview-desktop.jpg) 与 [`verification/preview-mobile.jpg`](verification/preview-mobile.jpg)：由正式截图自动生成的总览板。
- `verification/screens/`：20 张正式截图（桌面 10、移动 10，覆盖发布中心展开前后与手机上下屏）。

### 公网发布后实测

**2026-12-21 11:16（Asia/Shanghai）** 直接访问 <https://xiyu.tryworld.com.cn/>，独立执行 [`tools/verify_live.py`](tools/verify_live.py)，桌面与移动真实 Edge 共 **18 / 18** 通过。证据在 [`verification/production/live-production-report.json`](verification/production/live-production-report.json)、[`production-verify.log`](verification/production-verify.log) 与 `verification/production/` 的公网截图。

- 页面已在真实域名启动：标题「汐屿 · 给屏幕，留一点空白。」、XIYU 1.0 字标、原粒子画布、Xiyu Display / Xiyu Sans 字体均正常；桌面 `innerWidth = scrollWidth = 1440`，手机 `390 = 390`。
- 暖色终章、原生下载中心、两枚 SHA-256、真实附件目标、Esc 关闭/焦点归还，以及移动端点按关闭，全部在公网实测通过。
- 公网桌面 188 个请求、移动 187 个请求；**失败请求 0、页面或控制台错误 0、HTTP 错误 0**。运行时主机为站点自身 `xiyu.tryworld.com.cn`，以及 Cloudflare 边缘自动注入其托管分析探针的 `static.cloudflareinsights.com`；除此之外无第三方运行时主机，也无旧官网请求。
- 发布用静态资产已把原投影的 `/_astro/` 与 `/next/` 根路径别名放入站点根目录，修复仅本地映射时线上原模块 404 的问题；CSP 仅增列 Cloudflare 自家分析脚本与上报端点，使边缘探针不产生控制台报错。发布后再次通过本地 39 项回归和线上 18 项验收。

**验收没有做的事**：不实际点击任一安装包附件、不下载数十 MB 文件、不在本机运行安装器、不访问旧官网、不把外链是否当前联网可达写成保证。站内下载中心已对真实链接的协议、目标、文件名与校验文本做断言；附件可用性最终由 GitHub Releases 当时状态决定。

---

## 05 · 启动与日常预览

要求：Windows；路径含中文没问题。运行官网只需要 Python 3 标准库，不需安装 npm 包、Node、字体包或任何网络资源。

```powershell
# 进入本工程后；默认 http://127.0.0.1:8792/
python tools\serve.py

# 启动并自动打开默认浏览器
python tools\serve.py --open

# 8792 已被占用时换一个端口
python tools\serve.py --port 8793 --open
```

也可双击 [`一键启动.cmd`](一键启动.cmd)。脚本只监听 `127.0.0.1`，不修改系统代理、hosts、DNS，不安装任何东西。停止时关闭终端或 `Ctrl+C` 即可。直接双击 `index.html` 走 `file://` 不是推荐入口，字体、模块与镜像路径以经本地 HTTP 服务访问为准。

---

## 06 · 工程地图

```text
xiyu-official-site/
├─ 一键启动.cmd                     # Windows 双击预览
├─ index.html                        # 逆向 Payathon 底版 + 汐屿改写层接入
├─ README.md                         # 本说明
├─ official/
│  ├─ xiyu-official.css              # 暗色品牌改写、互动舞台、暖色终章、响应式、发布中心
│  ├─ xiyu-official.js               # 品牌/内容重建、四种此刻、下载弹窗、导航与焦点管理
│  ├─ release-data.js                # 当前版本、体积、SHA-256 与真实 GitHub Releases 附件
│  ├─ assets/                        # 四张供展示的官方产品素材
│  └─ fonts/                         # Xiyu Display / Sans 与授权文本
├─ offline/                          # 原逆向投影的离线运行适配，保留以便原引擎安全启动
├─ vendor/                           # 原站字体、图标、脚本、样式与 WebGL 资源镜像
├─ _astro/、next/                    # 静态托管的根路径资产别名，与 vendor 内对应文件一致
├─ tools/
│  ├─ serve.py                       # 零依赖本地 HTTP 预览服务
│  ├─ verify_official.py             # 39 项真实浏览器验收
│  ├─ verify_live.py                 # 公网正式域名发布后验收（桌面 + 移动）
│  ├─ make_preview.py                # 从正式截图生成总览板
│  └─ package_delivery.py            # 可复现打包 + SHA-256
├─ verification/
│  ├─ verification_report.json       # 机器可读最终验收报告
│  ├─ verification_console.txt       # 验收控制台日志
│  ├─ screens/                       # 正式截图
│  ├─ production/                    # 公网验收 JSON 与桌面/移动真实页面截图
│  └─ preview-desktop.jpg / preview-mobile.jpg
└─ dist/                             # 最终交付归档、总览板副本、校验文件
```

**可独立部署的网站文件**是 `index.html`、`official/`、`offline/`、`vendor/`、`_astro/`、`next/`，保持目录层级并部署在域名根路径。`_astro/` 与 `next/` 是生产静态托管所需的根路径映射；本地 `serve.py` 也可直接读取它们。当前新版已写入 `tide/site`、推送 GitHub `main`，并发布到 Cloudflare `xiyu-site` 的 `xiyu.tryworld.com.cn` 自定义域；安装包与原生应用发布是另一条真实 GitHub Releases 流程，本页不伪造或重签名安装包。

---

## 07 · 常用修改点

- **发布版本**：只改 `official/release-data.js`。保持附件确实来自官方发布、SHA 与文件相符，不要把本地示例路径伪装成真实安装包。
- **首页标题 / 文案 / 产品状态**：`official/xiyu-official.js` 内各 `build*` 函数与首屏初始化；四状态交互所需视觉在 `xiyu-official.css` 的 `.xy-island--*`、`.xy-state-*` 等块。
- **颜色 / 材质 / 响应式**：`official/xiyu-official.css` 顶部变量与各 `@media` 段。暖色终章有意与暗色形成节奏对照，不建议改回全页单一陶土橙。
- **交互**：下载中心为原生 dialog，键盘 Enter / Space 打开、Esc 关闭；关闭时归还打开按钮焦点。会话期间若改焦点逻辑，重新跑 D23–D25 与 M10–M11。

验收与重新打包：

```powershell
# 需要 Python playwright 与 Edge；脚本自己启本地服务、跑桌面+移动并关闭
python tools\verify_official.py

# 已发布网站的线上实测（默认 https://xiyu.tryworld.com.cn/）
python tools\verify_live.py

# 修改了验收期望值或截图后更新总览板
python tools\make_preview.py

# 重新生成 dist 归档、校验清单与预览副本
python tools\package_delivery.py
```

---

## 08 · 回退与隔离

新版已经上线；旧官网源码、旧部署副本、逆向临时工程与被否决的早期稿均已从工作区清除，不再保留并行旧版本。

- **本地预览**：关闭当前后台终端窗口或在其中 `Ctrl+C`；云端站点不受本地预览进程影响。
- **修改线上版本**：正式源码位于 `D:\codingXM\灵动岛\tide\site`（GitHub `main`）；改动经本地与线上验收后重新发布 Cloudflare `xiyu-site`。
- **紧急回退**：可在 Cloudflare Workers & Pages 的 `xiyu-site` 版本历史回滚，或从 Git 历史恢复上一版并重新发布。旧稿的版本性备份已刻意删除，不再占用工作区。
- **最终归档**：`dist\xiyu-official-site-v1.0.zip` 可独立解压到任意新目录，再由 `一键启动.cmd` 起站；`dist\SHA256SUMS.txt` 用于核对完整性。

本页是汐屿官网页面与产品交互演绎，不替代原生桌面程序，也不包含或重签名任何安装包。
