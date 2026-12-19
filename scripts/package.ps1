param(
    [switch]$SkipBuild,
    [string]$Executable,
    [string]$NsisCompiler,
    [string]$OutputDirectory,
    [string]$HaloExecutable,
    [switch]$Unsigned,
    [string]$SignTool,
    [string]$CertificateThumbprint,
    [string]$CertificateFile,
    [string]$CertificatePassword,
    [string]$TimestampUrl = 'https://timestamp.digicert.com'
)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path $PSScriptRoot -Parent
function Resolve-SignTool([string]$Requested) {
    $candidates = @()
    if ($Requested) { $candidates += $Requested }
    elseif ($env:XIYU_SIGNTOOL) { $candidates += $env:XIYU_SIGNTOOL }
    else {
        $kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
        if (Test-Path -LiteralPath $kits) {
            $candidates += @(Get-ChildItem -LiteralPath $kits -Directory -ErrorAction SilentlyContinue |
                Sort-Object Name -Descending |
                ForEach-Object { Join-Path $_.FullName 'x64\signtool.exe' })
        }
        $command = Get-Command signtool.exe -ErrorAction SilentlyContinue
        if ($command) { $candidates += $command.Source }
    }
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path -LiteralPath $candidate -PathType Leaf)) { return (Get-Item -LiteralPath $candidate).FullName }
    }
    throw 'Authenticode signing requested but signtool.exe was not found; install the Windows SDK or pass -SignTool (or use -Unsigned for a local preview build).'
}
function Invoke-Signing($Signer, [string]$File) {
    if (-not $Signer.TimestampUrl) { throw 'A trusted timestamp URL is required for signed releases.' }
    $arguments = @('sign', '/fd', 'sha256')
    if ($Signer.Thumbprint) { $arguments += @('/sha1', $Signer.Thumbprint) }
    else {
        $arguments += @('/f', $Signer.CertificateFile)
        if ($Signer.Password) { $arguments += @('/p', $Signer.Password) }
    }
    $arguments += @('/tr', $Signer.TimestampUrl, '/td', 'sha256', $File)
    & $Signer.Tool @arguments
    if ($LASTEXITCODE -ne 0) { throw "Authenticode signing failed: $File" }
    & $Signer.Tool verify /pa /tw "$($Signer.TimestampUrl)" /v $File
    if ($LASTEXITCODE -ne 0) { throw "Authenticode verification failed: $File" }
}
Push-Location $projectRoot
try {
    $version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    if (-not $version) { throw 'Cargo.toml has no package version.' }
    $numericMatch = [regex]::Match($version, '^(\d+)\.(\d+)\.(\d+)(?:-[0-9A-Za-z.-]+)?$')
    if (-not $numericMatch.Success) { throw "Unsupported package version: $version" }
    $fileVersion = "{0}.{1}.{2}.0" -f $numericMatch.Groups[1].Value, $numericMatch.Groups[2].Value, $numericMatch.Groups[3].Value
    $signer = $null
    if (-not $Unsigned) {
        if (-not $CertificateThumbprint -and $env:XIYU_SIGN_CERT_THUMBPRINT) { $CertificateThumbprint = $env:XIYU_SIGN_CERT_THUMBPRINT }
        if (-not $CertificateFile -and $env:XIYU_SIGN_CERT_FILE) { $CertificateFile = $env:XIYU_SIGN_CERT_FILE }
        if (-not $CertificatePassword -and $env:XIYU_SIGN_CERT_PASSWORD) { $CertificatePassword = $env:XIYU_SIGN_CERT_PASSWORD }
        if ($CertificateThumbprint -and $CertificateFile) { throw 'Choose either a certificate thumbprint or a PFX file, not both.' }
        if (-not $CertificateThumbprint -and -not $CertificateFile) { throw 'Signed releases require -CertificateThumbprint or -CertificateFile; use -Unsigned only for a preview build.' }
        if ($CertificateFile) { $CertificateFile = (Resolve-Path -LiteralPath $CertificateFile).Path }
        $signer = @{ Tool = (Resolve-SignTool $SignTool); Thumbprint = $CertificateThumbprint; CertificateFile = $CertificateFile; Password = $CertificatePassword; TimestampUrl = $TimestampUrl }
    }
    # 发布版不嵌入构建机器的用户目录和项目路径：依赖源码路径换成中性前缀，PDB 只记文件名。
    # 用 CARGO_ENCODED_RUSTFLAGS（\x1f 分隔）避免路径里的空格被拆开；它会覆盖 .cargo/config.toml 的 rustflags，所以带上 crt-static。
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
    $targetDirectory = if ($env:CARGO_TARGET_DIR) { [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR) } else { Join-Path $projectRoot 'target' }
    $privatePaths = @($targetDirectory, $projectRoot, $cargoHome, $env:USERPROFILE) | Where-Object { $_ } | Select-Object -Unique
    $env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static', "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$projectRoot=xiyu", '-C', 'link-arg=/PDBALTPATH:%_PDB%') -join [char]0x1f
    if ($env:CARGO_TARGET_DIR) { $env:CARGO_ENCODED_RUSTFLAGS += [string][char]0x1f + "--remap-path-prefix=$targetDirectory=target" }
    if (-not $SkipBuild) {
        if (-not $env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS = '2' }
        # QuickJS 的 C 断言使用宽字符源文件名，MSVC 要单独去掉构建目录前缀。
        $originalCL = $env:CL
        $originalTestBuild = $env:DAOZAI_TEST_BUILD
        $originalBundledHalo = $env:DAOZAI_BUNDLED_HALO
        $originalCpuProbe = $env:DAOZAI_BUNDLED_CPU_PROBE
        try {
            Remove-Item Env:DAOZAI_TEST_BUILD -ErrorAction SilentlyContinue
            if (!$HaloExecutable) {
                $haloOutput = Join-Path $targetDirectory 'halo-battery'
                & (Join-Path $projectRoot 'vendor/halo-battery/build.ps1') -OutputDirectory $haloOutput | Out-Host
                if ($LASTEXITCODE -ne 0) { throw '无线电量组件构建失败' }
                $HaloExecutable = Join-Path $haloOutput 'dist/daozai-halo.exe'
            }
            $env:DAOZAI_BUNDLED_HALO = (Get-Item -LiteralPath $HaloExecutable).FullName
            $cpuProbeOutput = Join-Path $targetDirectory 'cpu-temperature-probe'
            & (Join-Path $projectRoot 'tools/cpu-temperature-probe/publish.ps1') -OutputDirectory $cpuProbeOutput | Out-Host
            $env:DAOZAI_BUNDLED_CPU_PROBE = (Get-Item -LiteralPath (Join-Path $cpuProbeOutput 'CpuTemperatureProbe.exe')).FullName
            $trimFlags = $privatePaths | ForEach-Object { '"/d1trimfile:' + $_ + '"' }
            $env:CL = (@($originalCL) + $trimFlags) -join ' '
            cargo +stable-x86_64-pc-windows-msvc build --locked --release --features settings-web,sdk-js,sdk-material --bin xiyu --bin daozai-codex-adapter --target x86_64-pc-windows-msvc
            if ($LASTEXITCODE -ne 0) { throw 'Release build failed' }
        } finally {
            $env:CL = $originalCL
            $env:DAOZAI_TEST_BUILD = $originalTestBuild
            $env:DAOZAI_BUNDLED_HALO = $originalBundledHalo
            $env:DAOZAI_BUNDLED_CPU_PROBE = $originalCpuProbe
        }
    }
    if (-not $Executable) {
        $Executable = Join-Path $targetDirectory 'x86_64-pc-windows-msvc\release\xiyu.exe'
    }
    $binary = Get-Item -LiteralPath $Executable
    $adapter = Get-Item -LiteralPath (Join-Path $targetDirectory 'x86_64-pc-windows-msvc\release\daozai-codex-adapter.exe')
    foreach ($program in @($binary, $adapter)) {
        & (Join-Path $PSScriptRoot 'check-runtime.ps1') -Executable $program.FullName
        if ($program.VersionInfo.FileVersion -ne $version) { throw "$($program.Name) 的版本不匹配（资源为 $($program.VersionInfo.FileVersion)，期望 $version）" }
        $bytes = [IO.File]::ReadAllBytes($program.FullName)
        foreach ($encoding in @([Text.Encoding]::UTF8, [Text.Encoding]::Unicode)) {
            $content = $encoding.GetString($bytes).Replace('/', '\')
            foreach ($private in $privatePaths) {
                if ($content.IndexOf($private.Replace('/', '\'), [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$($program.Name) 包含本机构建路径（$($encoding.WebName)）" }
            }
        }
        if ($signer) { Invoke-Signing $signer $program.FullName }
    }
    if (-not $NsisCompiler) {
        $compiler = Get-Command makensis.exe -ErrorAction SilentlyContinue
        if ($compiler) { $NsisCompiler = $compiler.Source }
        elseif ($env:NSIS_HOME) { $NsisCompiler = Join-Path $env:NSIS_HOME 'makensis.exe' }
        else { $NsisCompiler = Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe' }
    }
    if (-not (Test-Path -LiteralPath $NsisCompiler)) { throw 'NSIS compiler not found; install NSIS or pass -NsisCompiler' }
    $packageName = "Xiyu-v$version-windows-x64"
    if (-not $OutputDirectory) { $OutputDirectory = Join-Path $projectRoot 'dist' }
    $outputDirectory = [IO.Path]::GetFullPath($OutputDirectory)
    $stagingDirectory = Join-Path $outputDirectory $packageName
    if (Test-Path -LiteralPath $stagingDirectory) { throw 'Package directory already exists' }
    New-Item -ItemType Directory -Path $stagingDirectory -Force | Out-Null
    Copy-Item -LiteralPath $binary.FullName -Destination (Join-Path $stagingDirectory 'xiyu.exe')
    Copy-Item -LiteralPath $adapter.FullName -Destination $stagingDirectory
    # ZIP 保留给免安装使用和应用内更新；普通用户只需下载安装 EXE。
    @('LICENSE','THIRD_PARTY_NOTICES.txt') | ForEach-Object {
        Copy-Item -LiteralPath (Join-Path $projectRoot $_) -Destination $stagingDirectory -Recurse
    }
    # 免安装包没有开始菜单：附带一个只调用 xiyu.exe --collect-diagnostics 的 cmd，汐屿打不开时双击收集。
    Copy-Item -LiteralPath (Join-Path $projectRoot 'installer\收集汐屿诊断.cmd') -Destination $stagingDirectory
    # setup.nsi 仍是实际安装引擎；对外分发的是内嵌该引擎的品牌安装器。
    # 两者在同一次构建中生成，避免发布脚本意外退回旧向导界面。
    $setup = Join-Path $outputDirectory "Xiyu-Setup-v$version-x64.exe"
    $shellOutput = Join-Path $outputDirectory "installer-shell-build"
    & (Join-Path $projectRoot 'installer\shell\build.ps1') -OutDir $shellOutput -AppExe $binary.FullName -MakeNSIS $NsisCompiler -AppVersion $version -AppFileVersion $fileVersion
    if ($LASTEXITCODE -ne 0) { throw 'Installer build failed' }
    $shell = Join-Path $shellOutput 'Xiyu-Setup-lab.exe'
    if (-not (Test-Path -LiteralPath $shell -PathType Leaf)) { throw 'Installer shell output is missing' }
    Copy-Item -LiteralPath $shell -Destination $setup
    Remove-Item -LiteralPath $shellOutput -Recurse -Force
    if ($signer) { Invoke-Signing $signer $setup }
    $archive = Join-Path $outputDirectory "$packageName.zip"
    Compress-Archive -LiteralPath $stagingDirectory -DestinationPath $archive
    @($setup, $archive) | ForEach-Object {
        $checksum = (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash.ToLowerInvariant()
        "$checksum  $([IO.Path]::GetFileName($_))"
    } | Set-Content -LiteralPath (Join-Path $outputDirectory 'SHA256SUMS.txt') -Encoding ascii
    Write-Output $setup
    Write-Output $archive
    if ($Unsigned) { Write-Warning 'Unsigned preview build: binaries and installer have no Authenticode signature.' }
} finally { Pop-Location }
