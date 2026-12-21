# 汐屿 XIYU · 官网

> 给屏幕，留一点空白。以逆向研究的暗金舞台为骨架、最小改动改写的官方产品站。

- **线上官网**：<https://xiyu.tryworld.com.cn/> · Cloudflare Worker `xiyu-site` · 当前静态版本 `7707390a-e00c-4e70-8a37-5e2a6da829c9`
- **本地预览**：<http://127.0.0.1:8793/>；在工程根目录执行 `python tools\serve.py`，或双击 `一键启动.cmd`
- **公开展示版本**：汐屿 `v1.0.0-preview.11`，Windows 10 / 11 x64，公开预览、未签名、MIT Open Source；本次官网性能代码提交 `8bf5f838`。
- **性能证据**：[`verification/performance-report.md`](verification/performance-report.md) · [`summary.json`](verification/performance/summary.json) · [`deployment.json`](verification/deployment.json)

## 01 · 这次性能优化做了什么

优化前，页面会同时载入整套原活动站的脚本、重复路径模块与不需要的图片，本地首轮实测 **183 个请求、约 21.55 MiB 线上传输字节**。视觉最终虽由汐屿薄层重写，但旧引擎的资源仍被真实下载与执行。此次没有删掉保留的页面功能，而是把交付给浏览器的内容整理成官网真正需要的那一份。

| 改动 | 具体做法 | 结果 |
| --- | --- | --- |
| 去掉重复与无关脚本 | 清理归档 HTML；同一模块不再同时从根路径与 `/vendor/` 各取一份；原活动赛程、弹窗控制器、无关动画模块不再交付 | 首轮脚本请求由 125 降为 19 |
| 样式只留生效部分 | 保留 5 份真正驱动原视觉的样式，加汐屿自有样式；移除重复导航、旧渠道等未用 CSS | 样式请求 13 → 6；不再应用整包原站样式 |
| 场景按需启动 | 首屏品牌层先显示；奖牌 3D、ASCII 塑形、暖白镜头等原场景标记为 `text/x-xiyu-module`，由 `loadLegacyScenes()` 启用后逐个导入，完成时发布 `data-xiyu-enhanced="ready"` 与 `xiyu:enhanced` | 首屏不等待重场景；完整增强后仍能操作九枚奖牌与四种此刻 |
| 内联品牌层 | 首屏暗暖 `XIYU` 遮罩、品牌 JS 与真实发布数据内联；归档 DOM 从头到尾不闪现为官网 | 无旧蓝首屏；不等待外链品牌脚本 RSC |
| 只下载真实用到的素材 | 只保留四张真实程序画面、品牌图与必要的场景资源；未用的旧活动图片、视频、脚本和字体退出交付 | 本地资源条目 185 → 28 |
| 字体与品牌图瘦身 | 汐屿展示字体子集化到页面实际汉字、拉丁字符与数字，共 182 字符；品牌图改为更小的 WebP，并补 128 / 160 / 192 图标供浏览器选合适尺寸 | 展示字体 24,608 → 19,272 bytes；品牌图 9,038 → 7,416 bytes |
| 压缩与本地服务 | `tools/build_runtime.py` 生成运行时；`tools/serve.py` 与 Cloudflare 静态资产使用 Brotli / gzip；本地服务修正别名缓存与压缩 | 本地传输 21.55 MiB → **224,552 bytes（100.64× 更少）** |

**这些是真实浏览器加载的同一份生产代码，不是静态示意。** 首屏可见的 XIYU 1.0 金属字、暗金三卡立场、九枚金属奖牌与丝带、平台事实、四个暖象牙岛状态、八条设计笔记、四张真实程序图、暖白 Lens 卡片、原生发布中心与暗金收尾仍保留。四种此刻是可交互的网页演绎，与真实应用运行界面分开表述；没有新增下载器、分析 SDK、远程字体或业务第三方请求。

## 02 · 实测结果与口径

使用 Microsoft Edge 159 headless、1440×1000、zh-CN、全新浏览器上下文。完整原始记录在 [`verification/performance`](verification/performance)，由 `tools/perf_measure.py` 采样，`tools/summarize_performance.py` 取中位数并生成对照。指标均保留原值；**只有总传输字节这一项在本地基线达到 100×，不能说整页每一项都快了 100 倍。**

| 指标 | 本地优化前 | 本地优化后中位数 | 公网优化前 | 公网优化后中位数 |
| --- | ---: | ---: | ---: | ---: |
| FCP | 484 ms | 468 ms | 3,876 ms | 1,424 ms |
| LCP | 3,168 ms | 468 ms | 9,524 ms | 6,200 ms |
| DOMContentLoaded | 2,592 ms | 126 ms | 8,991 ms | 1,924 ms |
| load | 3,140 ms | 144 ms | 11,042 ms | 2,160 ms |
| 长任务累计 | 2,034 ms / 8 次 | 1,142 ms / 5 次 | 3,255 ms / 19 次 | 695 ms / 5 次 |
| 浏览器请求 | 183 | 29 | 186 | 31 |
| 总传输（含 HTML） | 22,598,389 B | 224,552 B（**100.64× 更少**） | 6,578,535 B | 230,945 B（**28.49× 更少**） |
| 解码后字节（含 HTML） | 22,542,889 B | 583,797 B | 20,696,082 B | 570,357 B |
| 运行错误 / 失败资源 | 1 / 1（旧本地非致命） | 0 / 0 | 0 / 0 | 0 / 0 |

- **本地**：同机 loopback，无 CPU / 网络节流；优化前基线 1 次，优化后 3 次取中位数。三轮传输量一致，末态 13 个 Canvas。旧基线有 1 个归档脚本 `ERR_NO_BUFFER_SPACE`，属于旧版的非致命错误；新版本地三轮和公网三轮均无错。
- **公网**：直接访问 <https://xiyu.tryworld.com.cn/>，无额外节流，非固定线路基准；优化前采样 1 次，部署后采样 3 次取中位数。公网传输受 CDN 压缩与并发影响，与实际网络位置有关。
- **公网 LCP 没有量级跃升**：新首屏约 1.4–2.2 秒已经真实显示品牌与主标题（`firstHeroObservedWallMs`），但 3D / ASCII 等渐进场景初始化时，原引擎的动画会重新绘制主标题，浏览器将较晚那次绘制计为更大的 LCP 候选（约 5–6 秒）。FCP、请求数、总字节与长任务下降是真实的；完整交互后的 LCP 只从 9.5 秒降到约 6.2 秒，不应被总字节的 100.64× 掩盖。后续若继续优化，应针对这些第三方视觉模块的初始化与主线程占用，而不是把延迟加载误记为已完成。
- **桌面与手机分开**：完整功能验收本地 34 / 34、公网 20 / 20；首屏遮罩与释放回归本地、公网各 8 / 8。证据是实际脚本运行后的报告与截图，不把 sample 墙钟（包含采样等待）当作渲染耗时。

## 03 · 官网里保留了什么

1. **Hero / XIYU 1.0**：Canvas ASCII 粒子、金属 chrome、中文主张、桃金按钮、平台事实胶囊；桌面保留终端，手机隐藏终端并重排标题、CTA 与胶囊。原入场受慢资源阻塞的隐藏状态已由品牌层解除。
2. **暗金品牌字带**：滚动关键词与桃金描边延续原版节奏，替换赛事口号；原 `race-partners` DOM 仍保留为吸收容器，避免迟到模块 `querySelector` 为空。
3. **价值与材质**：暗金玻璃三卡、经济、操作约束与克制文案；九枚可拖动金属奖牌的材质/悬停/键盘控制与蓝银色挂带。丝带 OG 文案已换为 XIYU 2026 / XIYU，不伪造奖金与活动。
4. **四种此刻**：暖象牙 `rest`、`focus`、`music`、`agent` 岛；真实 DOM 交互、键盘方向键、ARIA 同步。专注可点击，计时从 25:00 真递减；是官网界面演绎，不操作桌面应用或通知。
5. **真实设计档案**：四张实际程序媒体图（专注运行时 24:59、安息 12:39、设置窗口、品牌图），原始宽高比、延迟加载与准确替代文本。四态网页图不冒充应用截图。
6. **白区细节 Lens**：16 张设计细节卡沿原固定画布滚动，头部随明暗切换，提升对比和完整说明条；手机仍是可读的单列，不把长说明压在卡上。
7. **站内原生发布中心**：`<dialog>` 选择安装版或免安装版，列出真实 `v1.0.0-preview.11` 文件名、字节数、SHA-256 与 GitHub Releases 链接；下载只在用户主动选择目标附件后发生，本站不打包、不重签应用。Esc / 关闭按钮 / 背景关闭后释放滚动并返还焦点。
8. **响应式与无障碍**：手机按 390×844 DPR2 真实触控验证；真实 `<button>`、可访问名称、键盘焦点与对比度；不冒称正式商业发布，预览版与开源事实清楚。

原归档 HTML 仍被用作保留组件的实现载体。品牌层在完整组合后才设 `data-xiyu-booted="true"`、淡出遮罩；场景增强完成后才标 `data-xiyu-enhanced="ready"`。不再使用大体积旧页全量运行的方式。

## 04 · 工程、构建与验收

```text
index.html                     最终发布入口：内联遮罩、保留的少量归档脚本、内联品牌层
official/
  source/xiyu-faithful.js      可读、可维护的品牌源 JS
  source/xiyu-faithful.css     可读、可维护的品牌源 CSS
  xiyu-faithful.js / .css      build_runtime.py 生成的正式压缩运行时
  release-data.js              真实发布版本、文件名、大小与 SHA-256
  assets/                      真实截图、品牌图与响应式图标
  fonts/_source/               字体源与字符记录；正式只发子集 woff2
vendor/, _astro/, next/        保留场景所需的原引擎与其资源（按需导入）
offline/                       本地运行辅助脚本与配置
tools/
  build_runtime.py             从 source 生成运行时；--check 校验
  build_inline.py              把发布数据、运行时安全嵌回 index，校验标记与哈希
  subset_fonts.py              可重复的展示字体子集化
  serve.py                     本地预览，路径别名、压缩、缓存
  perf_measure.py              同条件真实浏览器性能采样
  summarize_performance.py     保留原值生成多轮中位数与性能报告
  check_boot_guard.py          遮罩/首屏/延迟释放回归；--live 测线上
  verify_faithful.py           本地桌面 + 手机 34 项功能与视觉回归
  verify_live_faithful.py      只读公网 20 项验收，不触发附件下载
  make_preview.py / package_delivery.py  验收总览板与交付归档
verification/                  报告、截图、性能原始 JSON、生产证据
dist/                          带 SHA256SUMS 的最终交付包
```

构建顺序：修改 `official/source` 后运行 `python tools\build_runtime.py`，再运行 `python tools\build_inline.py --template index.html --write`。后者验证运行时安全、唯一标记、首屏遮罩与哈希。不要手工只改压缩后的 `official/xiyu-faithful.js` 或只用旧模板重建入口；那会丢掉首屏修复、内联脚本或新差异。可直接运行 `python tools\build_runtime.py --check` 检查压缩产物是否与 source 一致。

常用验收（PowerShell 建议 `$env:PYTHONUTF8='1'`；`python -X utf8` 亦可）：

```powershell
python -X utf8 tools\check_boot_guard.py
python -X utf8 tools\verify_faithful.py
python -X utf8 tools\perf_measure.py --url http://127.0.0.1:8794/ --label final-local-1
python -X utf8 tools\check_boot_guard.py --live
python -X utf8 tools\verify_live_faithful.py
python -X utf8 tools\summarize_performance.py
```

发布后证据（当前版本）：

| 证据 | 结果 |
| --- | --- |
| [`verification/report.json`](verification/report.json) | 本地 34 / 34，Edge 159，2026-12-22 01:03:46 +08:00 |
| [`verification/boot_guard_report.json`](verification/boot_guard_report.json) | 本地遮罩回归 8 / 8，2026-12-22 01:05:27 +08:00 |
| [`verification/production/live-production-report.json`](verification/production/live-production-report.json) | 公网 20 / 20，2026-12-22 01:14:04 +08:00；桌面 35 请求、手机 31 请求，业务请求全为本站，只有平台探针命中 Cloudflare 域名，零错误 |
| [`verification/live-boot-guard-report.json`](verification/live-boot-guard-report.json) | 公网遮罩 8 / 8，2026-12-22 01:12:01 +08:00 |
| [`verification/performance/summary.json`](verification/performance/summary.json) | 原始采样、六轮（本地三轮 + 公网三轮）统计与可复算比率 |
| [`verification/deployment.json`](verification/deployment.json) | 线上 Worker 版本、Git 提交、运行时哈希与验收时间 |

本地 25 张截图在 `verification/screens`，生产桌面 / 手机截图在 `verification/production`，加载遮罩证据在 `verification/boot`。概览板：`overview-desktop-1/2.jpg`、`overview-mobile-1/2.jpg` 在本目录。手机首屏约 1.6 秒仍出现入场动画时可能尚未到完整不透明，测试等待稳定态再验收，不将正常入场动画误判为缺失。

## 05 · 线上发布、回滚与边界

- 发布目标为 Cloudflare Worker `xiyu-site` 的静态资产，绑定自定义域 `xiyu.tryworld.com.cn`。新版正式版本：**`7707390a-e00c-4e70-8a37-5e2a6da829c9`**；从暂存 `public/` 部署，浏览器获取到的入口、JS、CSS、字体与本地 SHA-256 一致。Cloudflare 对 HTML 可能注入平台 beacon，响应体的 Edge 注入不属于站点源码；公网验收只允许本站与官方 Cloudflare 探针域。发布前旧版为 `0370227d-053d-41be-95a1-1d0e12425978`，仅用于对照与必要时版本回滚，不是当前线上。
- 回滚优先用 Cloudflare 版本回滚或从 Git 已知良好提交恢复 `site/`；本地可直接解压交付归档。此次仅改官网，不触碰 `src/`、`settings-web/`、`installer/` 或已发布应用标签。没有重打包、重签或上传新安装包。
- 原活动站主要由归档静态资源与逆向研究材料组成，可能是第三方权利资产；公开部署由项目所有者决定。汐屿原创文案、品牌字与图标随项目许可；原字体 OFL 文件在 `official/fonts/_source`。本项目不声明对第三方原始素材拥有版权，也不把原活动站全量当作正式产品网页。绝不在交付包中包含 `_work`、缓存或历史邮件／登录资料。
- 最终 ZIP 及 SHA-256 以 `dist/SHA256SUMS.txt` 为准；归档由 `tools/package_delivery.py` 重建，不继承旧性能版本的哈希。预览服务器没有后端业务接口、不保存访客数据；安装附件只链接到真实 GitHub Release，未在本工程中执行安装程序。
