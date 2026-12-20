# 汐屿安装器界面壳

`shell/` 是 WPF 单窗口安装体验，采用钴蓝背景、奶油纸面与珊瑚橙主按钮。它不重写安装引擎：窗口负责进度展示、键盘、安装位置选择、完成与错误提示，实际文件写入、快捷方式、卸载登记与升级逻辑仍由内嵌的已验证 NSIS 引擎执行。当前工作树准备版本为 `1.0.0-preview.11`（本地未签名候选，尚未发布）；安装器与主程序仍是未签名预览，更新清单由发布工作流独立签名。

## 环境

- Windows x64，.NET Framework 4.x（系统自带 `csc.exe`，使用 `%WINDIR%` 定位）。
- 仅编译界面壳不需要 Rust、WebView2 或 NSIS。若需要从零生成要内嵌的 `installer-engine.exe`，则需要 NSIS 3.13 和一个已构建的 `xiyu.exe`。

## 构建

```powershell
# 1) 复用一份已有的 installer-engine.exe：只验证／构建界面壳
.\installer\shell\build.ps1 -EnginePath C:\path\to\installer-engine.exe

# 2) 从产品二进制与 NSIS 重新构建内嵌引擎，再构建界面壳
.\installer\shell\build.ps1 -AppExe .\target\release\xiyu.exe -MakeNSIS C:\path\to\makensis.exe
```

脚本参数：

| 参数 | 说明 |
| --- | --- |
| `-OutDir` | 默认 `target\installer-shell`（被版本控制忽略）；该目录下的 `Xiyu-Setup-lab.exe` 是待验收产物 |
| `-EnginePath` | 复用已有 NSIS 引擎并复制到输出目录；若目标已是同一文件则跳过复制 |
| `-AppExe` | 构建新引擎时要内嵌的已构建 `xiyu.exe`；与 `-MakeNSIS` 一起使用 |
| `-MakeNSIS` | `makensis.exe` 路径；未给时依次读 `MAKENSIS` 环境变量、`PATH` |
| `-AppVersion` / `-AppFileVersion` | 传给 `installer/setup.nsi` 的版本，默认 `1.0.0-preview.11` / `1.0.0.0` |

若输出目录没有引擎且未指定 `-EnginePath`，`-AppExe` 为必填；脚本不会默默使用某台机器上的绝对路径。NSIS 工具链可用仓库 `scripts/get-nsis.ps1` 获取（固定版本与校验）。`tools/subset-font.py` 记录界面字体的子集来源；编译直接使用 `assets/xiyu-display.ttf`，其许可文本随源码保留。

脚本输出是 lab 构建名，不自动覆盖 GitHub 附件、不调用正式签名、不改写标签。正式发布由 `scripts/package.ps1` 与版本标签工作流调用并整理命名；附件名称、校验值与验证边界以 `CHANGELOG.md` 和发布记录为准。

## 运行与验证

- `Xiyu-Setup-lab.exe`：正常启动，保留克制的界面动效。
- `Xiyu-Setup-lab.exe --still`：给截图与静态检查使用，不改变安装行为。
- 设置环境变量 `XIYU_REDUCED_MOTION=1`，或关闭 Windows 的客户端区域动画，会跳过界面动效；产品流程仍可操作。

源码内 `SetupWindow` 构造界面、显示进度并把完成页的“打开汐屿”委托给安装目录中的程序。错误写临时目录 `xiyu-installer-preview-error.log`，便于定位环境问题，不自动上传。安装器不是代码签名或 SmartScreen 信誉的替代品；真实签名仍需证书与可信时间戳，见 `docs/release-signing.md`。
