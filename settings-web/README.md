# settings-web — 汐屿的液态玻璃设置窗前端

React 19 + Vite 8 + Tailwind 4 + `@ui-sdk/react`。视觉组件基于 `bilalgursen/liquid-glass`（MIT，见 `LICENSE-liquid-glass`）。前端负责呈现与乐观交互；所有写入、权限校验、持久化与系统动作均由 Rust 宿主 `src/glass_settings.rs`、`src/settings_schema.rs` 及对应玻璃模块复核。

## 构建

```powershell
pnpm install --frozen-lockfile
pnpm exec tsc --noEmit
pnpm run build          # vite build + scripts/inline.mjs → dist/settings.html
```

根目录 `build.rs` 在启用 `settings-web` 时调用前端构建并把 `dist/settings.html` 复制为 `OUT_DIR/settings_web.html`，由 Rust `include_str!` 内嵌进可执行文件。

```powershell
cargo check --features settings-web,sdk-js,sdk-material --bin xiyu
cargo build --features settings-web,sdk-js,sdk-material --bin xiyu
```

`pnpm run dev` 在 5199 端口启动浏览器演示模式（无 `window.ipc` 时使用 `DEMO_SNAPSHOT`，写入仅在内存中），只用于视觉调试，不代表真实桌面宿主。

## 宿主协议（`src/settings_web.rs`）

- 宿主 → 页面：`window.xiyuReceive(payload)` 推送完整快照；`window.xiyuBoot(theme)` 写入首屏主题。
- 页面 → 宿主：`window.ipc.postMessage(JSON.stringify(...))`
  - `ready`：首帧就绪。
  - `patch`：`{type:'patch', id, changes}`，字段名即快照键或带命名空间的字段键；序号与回执用于失败回滚。
  - `action`：`{type:'action', action, value?, id?}`，支持声明式控件动作、页面内导航与宿主动作（如 `prepare_web_view`、`apply_hotkey`、`open_hidden_icons`、`welcome_get_started`、`plugin_glass_action`）。
  - `window`：最小化、关闭、拖拽等原生窗控。
- 宿主可选择推送 `route` 主动切换到指定页面；快照中的 `welcome` 用于一次性首次启动／迁移说明。通知 `notice` 表示保存回执。

## 页面与入口

- 全部 17 个设置导航页均由 Rust 生成的 schema 或专用玻璃模块提供真实数据与控件；旧 egui 设置窗不再是运行入口或回退路径。
- `通用`、`外观`、`位置`、`页面管理`、`音乐`、`专注与健康`、`待办与置物`、`消息提醒`、`邮箱`、`日程`、`AI 额度`、`天气`、`时光岛`、`性能`、`无线设备`、`插件`、`关于`。
- 高级流程（账号连接／重连、插件集市及权限确认、通知来源授权、邮件账号测试、软件更新、自动避让选择器等）在玻璃页面内完成；敏感值只写不回显，持久化失败由宿主回滚并提示。

## 代码地图

- `src/App.tsx`：快照应用、等待队列、导航、主题、欢迎层、回执提示。
- `src/schema.tsx`：声明式页面渲染、乐观控件状态、危险操作确认。
- `src/glass.css`：钴蓝浅色与深海深色主题、玻璃材质及可访问性对比度。
- `src/components/glass-button.tsx`：SDK 按钮的统一封装与可访问文案。
- `src/components/liquid-glass/`：玻璃控件与镜面渲染引擎。
- `src/fonts/`：界面字体。

## 视觉与交互注意点

- 浅色／深色主题由已解析的设置值控制，分段控件的选中状态与文字对比不依赖系统配色。
- 窗口为 880×660；长表单与列表在内容区滚动并保留标题栏、导航与保存回执可见。
- 危险操作先展示后果并等待用户确认；刷新集市目录等后台任务不阻塞界面线程。
- 新增字段需同时在宿主快照与校验中实现；不以演示数据伪造保存成功。
