# 汐屿发布签名路径

`scripts/package.ps1` 默认只允许有 Authenticode 签名的构建。证书不可用或没有明确要求预览时，它会在构建前失败；`-Unsigned` 是显式的本地／预发布例外，产物必须标注 `NotSigned`，不能当作受信任的正式版。

## 提供证书

推荐从环境变量提供秘密，避免把密码写进命令历史、脚本或仓库：

```powershell
$env:XIYU_SIGN_CERT_THUMBPRINT = '<当前用户证书存储中代码签名证书的 SHA-1 指纹>'
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/package.ps1 `
  -NsisCompiler '<NSIS 3.13 的 makensis.exe>' -OutputDirectory '<新的输出目录>'
```

也可用 PFX 文件：

```powershell
$env:XIYU_SIGN_CERT_FILE = '<仓库之外的 .pfx 路径>'
$env:XIYU_SIGN_CERT_PASSWORD = '<从秘密管理器注入，不写入仓库>'
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/package.ps1 `
  -NsisCompiler '<NSIS 3.13 的 makensis.exe>' -OutputDirectory '<新的输出目录>'
```

`-CertificateThumbprint`、`-CertificateFile`、`-CertificatePassword` 也可显式传参；不要同时给指纹与文件。工具默认在 Windows Kits 中找 `signtool.exe`，或接受 `-SignTool`／`XIYU_SIGNTOOL`。默认时间戳服务 `https://timestamp.digicert.com`，可用 `-TimestampUrl` 替换为受信任 RFC 3161 SHA-256 服务；空值直接失败。

## 签名与验证

脚本依次对 `xiyu.exe`、兼容适配器和最终 `Xiyu-Setup-v*.exe` 运行 `signtool sign /fd sha256 /tr <url> /td sha256`（或等价证书参数），每次签名后运行 `signtool verify /pa /tw <url> /v`；任何一步非零立即终止。生成的归档与 `SHA256SUMS.txt` 最后写出。

发布前应在清洁机器或隔离账户对**最终 setup** 再执行：

```powershell
Get-AuthenticodeSignature -LiteralPath '<setup.exe>' |
  Format-List Status, StatusMessage, @{n='Subject';e={$_.SignerCertificate.Subject}},
    @{n='Thumbprint';e={$_.SignerCertificate.Thumbprint}}
signtool verify /pa /all /v '<setup.exe>'
```

状态应为 `Valid`，主体与预期证书一致；安装后的 `xiyu.exe` 也应单独验签。归档应基于已签二进制，校验和应重新生成并回下载核对。不要只验安装器而忽略被释放的主程序，也不要把自签名、离线测试证书或 `NotSigned` 写成商业签名成功。

## 本机状态与未完成项

当前开发会话没有可用的受信任代码签名证书，也没有成功获得公开时间戳的记录。已真实验证的是：无凭据时默认打包被拒绝；`-Unsigned` 成功产出预览并明确给出警告；官方 NSIS 安装器可安装。商业证书签发、HSM／令牌操作、时间戳网络成功与 SmartScreen 声誉累积必须在持证发布环境完成，本仓库没有为此伪造证书或放宽默认门。
