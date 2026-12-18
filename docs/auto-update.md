# 自动更新：从推送标签到产品内安装

汐屿使用一条单向发布链路，不依赖某台电脑持续开机，也不在官网保存签名私钥。

```text
版本标签 vX.Y.Z[-preview.N]
        │  GitHub Actions：构建 → 品牌安装器 → 便携 ZIP → 清单签名
        ▼
GitHub Release（draft；包、校验和、update.json 全部到位后发布）
        │  GET https://xiyu.tryworld.com.cn/api/releases/latest
        ▼
Cloudflare Worker（筛选已发布版本，只代理原始签名清单）
        ├──────────────► 官网：验签 → 同步版本、大小、下载与发布说明链接
        └──────────────► 汐屿：验签 → 后台下载 → 校验 ZIP / 程序 → 安全替换
```

## 发布一个新版本

1. 将 `Cargo.toml`、`app.rc` 和安装器壳的显示版本改为同一个新版本号，例如 `1.0.0-preview.7`。预发布标签必须含连字符；正式版使用 `X.Y.Z`。
2. 在 `CHANGELOG.md` 顶部增加 `## v1.0.0-preview.7 …` 一节。该节会成为 GitHub Release 和应用内展示的更新说明。
3. 在默认分支推送与版本完全一致的标签：

   ```powershell
   git tag v1.0.0-preview.7
   git push origin v1.0.0-preview.7
   ```

`Release` 工作流先核对标签与 `Cargo.toml`，再构建 `xiyu.exe`、适配器、内嵌 NSIS 引擎的钴蓝品牌安装器和便携 ZIP。它把私钥只注入清单签名步骤，以仓库 Secret `XIYU_UPDATE_SIGNING_KEY` 提供（Ed25519 PKCS#8 DER 的 Base64）。私钥不在仓库、网站代码或站点服务器中。

只有全部产物已上传且 `update.json` 最后到位后，工作流才把草稿 Release 改为公开。官网与客户端无需重新部署、无需人工改网址；下一次请求就会看到新版本。普通分支推送不会触发发布。

## 更新清单与两层校验

Release 资产 `update.json` 同时供官网和桌面端读取：

- `payload` 是版本唯一事实来源：schema、版本、通道、说明、发布页、安装程序与便携包的精确文件名/大小/SHA-256，以及便携包内 `xiyu.exe` 的二进制 SHA-256。
- `signature` 是内置 Ed25519 公钥对应的签名，签名输入为 `payload` 的键排序、无多余空白的 UTF-8 JSON。官网在浏览器 WebCrypto 中验签，Rust 客户端用 `ring` 验签。Worker 只负责选择和代理，不签任何东西。
- 客户端还会确认 HTTPS、GitHub 发布下载路径、版本与文件名、通道和大小上限。之后下载的 ZIP 必须同时匹配清单摘要与大小，安装脚本解出的 `xiyu.exe` 必须匹配二进制摘要；替换前保留 `previous.exe`，替换失败会写回旧程序。
- 清单签名证明“这份更新说明、版本号和摘要来自持有发布私钥的人”。它不是 Windows 商业代码签名。当前预览包的 EXE 仍无 Authenticode 签名，SmartScreen 可能显示未知发布者；官网会如实写“未签名的预览版本”。

正式地址编译在客户端中，发布时不能被重定向到任意服务器。仅桌面端开发测试可设置 `XIYU_UPDATE_FEED=http://127.0.0.1:<port>/api/releases/latest`；此时只接受回环地址，方便本地检验下载与安装链路。

## 客户端行为

入口位于设置 → 关于汐屿。默认开启自动检查并下载：

- 启动约 12 秒后检查一次，此后约每 24 小时检查；没有新版本不打扰。
- 发现比当前版本更新的已验证发布时，后台下载并暂存。就绪后下次正常退出时由独立 PowerShell 脚本替换程序并保留用户数据，不强制打断正在使用的汐屿；也可点“立即重启更新”。
- “检查更新”是显式手动检查；发现后按钮变“下载并安装”，下载、校验完成后自动重启进入新版本。
- 关闭自动选项只取消后台请求，不会偷偷删除已下载、已验签的暂存包。后台下载失败静默并延后重试；手动失败显示具体错误。
- 预发布版可升级到更高的预览版，也可升到更高正式版；正式版不会自动或手动降到预览版，也不会自动接收预览版。相等或更旧的清单不触发更新。
- 官网初始静态内容是内置兜底，API 不可达、响应损坏、签名错误或版本不够新时保持原下载，不报错、不展示未验签内容。

实际更新脚本在 `installer/update.ps1`，会在替换前检查目标位于程序自身目录、拒绝目录联接路径和 ZIP 路径穿越；缓存目录只允许 `%LOCALAPPDATA%\Xiyu\Updates` 下本次创建的工作目录。替换后同步卸载登记版本与体积。二进制版本校验接受实际文件版本号或数字三元组的 `.0` 形式；完整性由发布时签名的二进制 SHA-256 提供。

## 本地验证

```powershell
cd tide/site
node --test worker/releases.test.mjs
npm run build

cd ../..
$env:CARGO_INCREMENTAL='0'
cargo test --lib --locked brand_update -q
cargo test --lib --locked auto_update_defaults_on_and_remembers_the_choice -q
```

浏览器与本地清单集成验收可用真实签名的测试载荷覆盖：正常同步预览版/正式版、篡改版本/大小/签名/下载地址、旧版降级、未知密钥、HTTP 502、非 JSON 与离线回退。测试私钥只保存在构建机的 `outputs/update-signing/`（被版本控制忽略），不入库。

## 边界与恢复

- 该流程覆盖 Windows x64 的安装版与便携版。它只替换 `xiyu.exe`，保留用户数据和卸载器；适配器若单独运行，其旧版本不承诺在同一事务中升级。需要完整替换或修复安装时，请重新运行新版安装器。
- 如果安装脚本在退出替换阶段失败，回滚旧 `xiyu.exe` 并在可行时重新启动；具体错误写入更新目录的 `error.txt` / 客户端 `diagnostics/updates.log`。
- 若签名私钥疑似泄露，应停止自动发布、轮换密钥并发布一个带新公钥的版本；旧客户端只信任旧公钥，不能凭服务器返回内容更换信任根。
- Cloudflare 缓存最长 300 秒。刚把草稿改为公开后，旧清单可能在缓存 TTL 内仍由边缘返回；客户端只接受高于当前版本的版本，不会因此反复安装。
