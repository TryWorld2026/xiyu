# 汐屿官网 · 源码说明

`xiyu-web` 是部署在 [xiyu.tryworld.com.cn](https://xiyu.tryworld.com.cn/) 的静态官网源码。纯 Vite + 原生 HTML / CSS / JavaScript，没有前端框架、运行时 CDN、站内自建分析 SDK 或 Cookie。线上由 Cloudflare 托管，其边缘层可能向 HTML 注入 Cloudflare Web Analytics 探针；这不是本站源码中的功能，源码与测试报告不应声称线上没有任何托管方探针。

## 本地开发

需要 Node.js 与 npm（Vite 7）。开发与自动化验证使用 Edge / Chromium 时，安装 `npm ci` 中的 `playwright-core` 即可，无需提交浏览器二进制。

```powershell
npm ci
npm run dev       # 默认 127.0.0.1:5173，固定热更新
npm run build     # 输出 dist/
npm run preview   # 127.0.0.1:4174，严格端口
```

`dist/` 可直接部署到任意静态托管。当前线上使用 Cloudflare Worker 静态资产；部署命令、凭据与机器路径不属于仓库。

## 目录

| 路径 | 用途 |
| --- | --- |
| `index.html` | 全部语义内容、四个可交互产品状态、真实截图与实测数据 |
| `src/styles.css` | 钴蓝／奶油／黄油／珊瑚橙设计、响应式、布局与减少动效基础规则 |
| `src/motion.js` | 入场与滚动编排、数字计数、状态钩子、`prefers-reduced-motion` 处理 |
| `src/motion.css` | 产品演绎与章节插画动效；全部动画规则限定在 `no-preference` 内 |
| `src/main.js` | 专注与演示播放器、真实本地时钟、选项卡键盘与 ARIA、手绘实测折线 |
| `src/idle-data.js` | 最终 preview.3 的 173 个稳态区间与补充统计，原值为实测导出 |
| `public/fonts/` | 自托管字体子集及各自的 SIL OFL 许可文本 |
| `public/media/` | 真实产品窗口捕获与品牌小图标；不带 AI 生成的假产品截图 |

## 动效与内容原则

- **先内容，后增强。** 页面在无 JavaScript、脚本失败和减少动效时不隐藏内容：初态隐藏与循环仅在启用动效时添加根类 `motion-ready` 或 `is-live` 后发生。客户端也不依赖动画运行才能使用专注、音乐或切换选项卡。
- **可操作的就是产品演绎，真实捕获另标明。** 首屏奶油岛能切换专注／音乐／Agent／静息。专注有真实倒计时与剩余弧，音乐是静音演示、只模拟带时长的播放进度；这些不外宣为真实 App 截图。真实桌面捕获只作展示，不伪造状态。
- **动效只是解释。** 主轴有入场编排、滚动渐显、聚焦环脉冲、唱片声波、Agent 菱形呼吸、天气漂移、实拍画框光晕、实测折线绘制与数字计数。离屏场景暂停，关键交互不依赖指针悬停；`prefers-reduced-motion` 下移除空间运动、循环与计数并恢复最终数字，仍保留即时切换和可读状态。
- **数据不捏造。** 图表取 `src/idle-data.js` 的 173 个稳态区间，无平滑、补点或动画重采样；均值 2.965%、峰值约 10.58%，纵轴满量程 12%。这是单台 Windows 主机约 15 分钟的静息观察，不是跨机性能保证。完整原始记录与回归范围见仓库 `CHANGELOG.md` 和 `docs/product-blueprint.md`。
- **真实截图。** `shot-focus.png`、`shot-settings.png`、`shot-rest.png` 出自最终 preview.3 的窗口／设置捕获，只做透明范围裁切或原图引用；`idle-data.js` 由实测 CSV 导出，均为静态资产，不在页面运行时读取用户数据。

## 字体

- **Xiyu Display**：由得意黑 Smiley Sans（SIL OFL 1.1）取用所需字符生成的站点子集，OFL 见 `public/fonts/smiley-sans-OFL.txt`。
- **正文**：由 Noto Sans SC（SIL OFL 1.1）取用所需字符生成的变量字体子集，许可见 `public/fonts/noto-sans-sc-OFL.txt`。

字体文件随站点自托管；新增文案时请确认所需字符仍在子集内。两者均非系统字体或图片替代文本。

## 验证建议

改动文案、字体、图片或动效后，至少做一次：

1. `npm run build`，确认构建成功与产物路径完整。
2. 用真实浏览器打开桌面宽度与 320–390 px 窄屏，启用正常与减少动效，滚动完整页面，检查控制台、资源请求、横向溢出和布局。
3. 键盘走通四个状态选项、时长切换、开始／暂停／重置、演示播放与重置；检查状态消息与焦点顺序。
4. 对四态与窄屏跑可访问性审计；若改了颜色或背景，按实际墨迹重算对比度（渐变只配置 `axe` 仍可能不完整）。
5. 部署后核对公开 HTML、CSS、JS、字体、图片与源码构建内容一致，并实际点击 Releases 下载链接。

历史实跑结果和其适用范围在根目录 `README.md`、`CHANGELOG.md`、`docs/product-blueprint.md`；自动化截图不应被写成永久不变的质量保证。
