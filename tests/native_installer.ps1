param([Parameter(Mandatory=$true)][string]$NsisCompiler)
$ErrorActionPreference = 'Stop'
$project = Split-Path $PSScriptRoot -Parent
$id = 'DaozaiSetupTest' + [Guid]::NewGuid().ToString('N')
$name = '岛仔安装测试-' + $id.Substring(15,8)
$root = Join-Path $project ('target\' + $id)
$installed = Join-Path $root 'installed files'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\' + $id
$data = Join-Path $env:APPDATA $id
New-Item -ItemType Directory -Path $root -Force | Out-Null
$sentinel = Join-Path $data 'settings.txt'
$source = Join-Path $root 'fixture.cs'
'class Fixture { static void Main() { } }' | Set-Content -LiteralPath $source
$fixture = Join-Path $root 'fixture.exe'
& (Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe') /nologo /target:winexe "/out:$fixture" $source
if ($LASTEXITCODE -ne 0) { throw '测试程序编译失败' }
$setup = Join-Path $root 'Daozai-TestInstaller.exe'
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public sealed class XiyuDialog {
    public IntPtr Handle;
    public int ProcessId;
    public string Title = "";
    public bool HasRetry;
    public bool HasCancel;
}

public static class XiyuDialogProbe {
    private delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")]
    private static extern bool EnumWindows(EnumWindowsProc callback, IntPtr lParam);
    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetClassName(IntPtr hWnd, StringBuilder name, int count);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int count);
    [DllImport("user32.dll")]
    private static extern IntPtr GetDlgItem(IntPtr hDlg, int id);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern bool PostMessage(IntPtr hWnd, uint message, IntPtr wParam, IntPtr lParam);

    public static XiyuDialog[] Dialogs() {
        var result = new List<XiyuDialog>();
        EnumWindows((hWnd, unused) => {
            if (!IsWindowVisible(hWnd)) return true;
            var cls = new StringBuilder(64);
            if (GetClassName(hWnd, cls, cls.Capacity) == 0 || cls.ToString() != "#32770") return true;
            uint pid;
            GetWindowThreadProcessId(hWnd, out pid);
            var caption = new StringBuilder(512);
            GetWindowText(hWnd, caption, caption.Capacity);
            result.Add(new XiyuDialog {
                Handle = hWnd,
                ProcessId = (int)pid,
                Title = caption.ToString(),
                HasRetry = GetDlgItem(hWnd, 4) != IntPtr.Zero,
                HasCancel = GetDlgItem(hWnd, 2) != IntPtr.Zero,
            });
            return true;
        }, IntPtr.Zero);
        return result.ToArray();
    }

    public static bool ClickCommand(IntPtr hWnd, int command) {
        return PostMessage(hWnd, 0x0111, new IntPtr(command), IntPtr.Zero);
    }
}
'@
& $NsisCompiler /V2 /WX "/DAPP_ID=$id" "/DAPP_NAME=$name" "/DAUTOSTART_VALUE=$id" "/DLEGACY_MUTEX_NAME=$id.Legacy" /DAPP_VERSION=9.8.7 /DAPP_FILE_VERSION=9.8.7.0 "/DPROJECT_DIR=$project" "/DSOURCE_EXE=$fixture" "/DOUTPUT_FILE=$setup" (Join-Path $project 'installer\setup.nsi')
if ($LASTEXITCODE -ne 0) { throw '测试安装器编译失败' }
New-Item -ItemType Directory -Path $data -Force | Out-Null
Set-Content -LiteralPath $sentinel -Value 'keep-user-data'
function Run-Setup {
    param([string[]]$Options = @(), [switch]$UseRegisteredPath)
    $arguments = @('/S') + $Options
    if (-not $UseRegisteredPath) { $arguments += "/D=$installed" }
    $process = Start-Process -FilePath $setup -ArgumentList $arguments -WindowStyle Hidden -PassThru
    if (-not $process.WaitForExit(30000) -or $process.ExitCode -ne 0) { throw '安装失败或超时' }
}
function Assert-Installed {
    param([bool]$Desktop = $true, [bool]$AutoStart = $false)
    $entry = Get-ItemProperty -LiteralPath $key
    if ($entry.InstallLocation -ne $installed -or $entry.DisplayVersion -ne '9.8.7') { throw '安装注册信息不正确' }
    if ($entry.UninstallString -ne ('"' + (Join-Path $installed 'Uninstall.exe') + '"')) { throw '卸载命令不正确' }
    if (-not ($entry.EstimatedSize -gt 0 -and $entry.EstimatedSize -lt 100000)) { throw "登记大小不正确：$($entry.EstimatedSize) KB" }
    if ((Get-FileHash (Join-Path $installed 'xiyu.exe')).Hash -ne (Get-FileHash $fixture).Hash) { throw '程序复制不正确' }
    $shell = New-Object -ComObject WScript.Shell
    $desktopLink = Join-Path $shell.SpecialFolders.Item('Desktop') "$name.lnk"
    if ((Test-Path -LiteralPath $desktopLink) -ne $Desktop) { throw '桌面快捷方式选项未生效' }
    $paths = @((Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$name.lnk"))
    if ($Desktop) { $paths += $desktopLink }
    foreach ($path in $paths) {
        if (-not (Test-Path -LiteralPath $path)) { throw "快捷方式不存在：$path" }
        # WScript 在英文系统上读取中文快捷方式文件名时可能返回空目标；复制原始文件后检查同一份内容。
        $probe = Join-Path $root 'shortcut-probe.lnk'
        Copy-Item -LiteralPath $path -Destination $probe -Force
        $actual = $shell.CreateShortcut($probe).TargetPath
        $expected = Join-Path $installed 'xiyu.exe'
        if (-not (Test-Path -LiteralPath $actual) -or (Get-Item -LiteralPath $actual).FullName -ne (Get-Item -LiteralPath $expected).FullName) { throw "快捷方式目标不正确：$actual；预期：$expected" }
    }
    $run = (Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue).$id
    if ($AutoStart) {
        if ($run -ne ('"' + (Join-Path $installed 'xiyu.exe') + '"')) { throw '开机自启选项或路径不正确' }
    } elseif ($run) { throw '未勾选自启却设置了开机启动' }
    if ((Get-Content -LiteralPath $sentinel -Raw).Trim() -ne 'keep-user-data') { throw '用户数据被修改' }
}
function Find-RunningDialog {
    param([int]$ProcessId = 0, [int]$TimeoutMilliseconds = 12000)
    $until = [DateTime]::UtcNow.AddMilliseconds($TimeoutMilliseconds)
    do {
        $found = @([XiyuDialogProbe]::Dialogs() | Where-Object {
            $_.HasRetry -and $_.HasCancel -and ($ProcessId -eq 0 -or $_.ProcessId -eq $ProcessId)
        })
        if ($found.Count -gt 0) { return $found[0] }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $until)
    throw '未找到运行中提示的重试/取消对话框'
}
try {
    # 交互入口在展示安装选项前就检查实例；取消不写任何文件，退出应用后“重试”继续进入安装页面。
    $probeProcess = $null
    try {
        $mutex = [Threading.Mutex]::new($false, "Local\$id.SingleInstance")
        try {
            $probeProcess = Start-Process -FilePath $setup -PassThru
            $dialog = Find-RunningDialog -ProcessId $probeProcess.Id
            if (-not [XiyuDialogProbe]::ClickCommand([IntPtr]$dialog.Handle, 2)) { throw '无法发送取消' }
            if (-not $probeProcess.WaitForExit(10000) -or $probeProcess.ExitCode -eq 0) { throw '取消安装后未正常退出' }
            if ((Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath $installed)) { throw '取消安装仍写入了文件' }
            Write-Output '通过：运行中交互安装提前提示，取消不写入'
        } finally { $mutex.Dispose() }
        $mutex = [Threading.Mutex]::new($false, "Local\$id.SingleInstance")
        try {
            $probeProcess = Start-Process -FilePath $setup -PassThru
            $dialog = Find-RunningDialog -ProcessId $probeProcess.Id
            # 模拟用户从托盘退出应用，再点提示框的“重试”。
            $mutex.Dispose()
            $mutex = $null
            if (-not [XiyuDialogProbe]::ClickCommand([IntPtr]$dialog.Handle, 4)) { throw '无法发送重试' }
            $deadline = [DateTime]::UtcNow.AddSeconds(12)
            $continued = $false
            while ([DateTime]::UtcNow -lt $deadline -and -not $probeProcess.HasExited) {
                $pages = @([XiyuDialogProbe]::Dialogs() | Where-Object { $_.ProcessId -eq $probeProcess.Id -and -not $_.HasRetry })
                if ($pages.Count -gt 0) { $continued = $true; break }
                Start-Sleep -Milliseconds 100
            }
            if (-not $continued) { throw '退出应用后点击重试未进入安装向导' }
            Stop-Process -Id $probeProcess.Id -Force
            $null = $probeProcess.WaitForExit(10000)
            if ((Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath $installed)) { throw '重试后未确认安装便写入了文件' }
            Write-Output '通过：退出运行实例后重试可继续，确认前不替换文件'
        } finally {
            if ($mutex) { $mutex.Dispose() }
        }
    } finally {
        if ($probeProcess -and -not $probeProcess.HasExited) { Stop-Process -Id $probeProcess.Id -Force }
    }
    Run-Setup
    Assert-Installed
    Write-Output '通过：首次安装、含空格路径、快捷方式和卸载注册'
    # 已安装状态下的交互卸载：先看到运行提示，点取消后程序和注册信息都保留。
    $uninstallPromptProcessId = 0
    $mutex = [Threading.Mutex]::new($false, "Local\$id.SingleInstance")
    try {
        $uninstaller = Start-Process -FilePath (Join-Path $installed 'Uninstall.exe') -PassThru
        $dialog = Find-RunningDialog
        $uninstallPromptProcessId = $dialog.ProcessId
        if (-not [XiyuDialogProbe]::ClickCommand([IntPtr]$dialog.Handle, 2)) { throw '无法取消卸载提示' }
        Start-Sleep -Milliseconds 700
        if (-not (Test-Path -LiteralPath $key) -or -not (Test-Path -LiteralPath (Join-Path $installed 'xiyu.exe'))) { throw '取消卸载提示后仍删除了程序' }
        Write-Output '通过：运行中交互卸载在确认前提示，取消保留程序和记录'
    } finally {
        $mutex.Dispose()
        if ($uninstallPromptProcessId -ne 0) {
            try { $p = Get-Process -Id $uninstallPromptProcessId -ErrorAction Stop; if (-not $p.HasExited) { Stop-Process -Id $uninstallPromptProcessId -Force } } catch {}
        }
    }
    Set-Content -LiteralPath (Join-Path $installed 'xiyu.exe') -Value 'previous-version'
    Set-Content -LiteralPath (Join-Path $installed 'uninstall.ps1') -Value 'previous-uninstaller'
    Set-ItemProperty -LiteralPath $key -Name UninstallString -Value 'powershell.exe legacy-uninstall.ps1'
    Run-Setup
    Assert-Installed
    if (Test-Path -LiteralPath (Join-Path $installed 'uninstall.ps1')) { throw '旧卸载脚本未移除' }
    Write-Output '通过：覆盖升级、旧脚本安装迁移、保留数据'
    Run-Setup -Options @('/DESKTOP=0','/AUTOSTART=1')
    Assert-Installed -Desktop $false -AutoStart $true
    Write-Output '通过：取消桌面快捷方式、开启自启'
    Run-Setup -UseRegisteredPath
    Assert-Installed -Desktop $false -AutoStart $true
    Write-Output '通过：升级保留现有路径和选项'
    Run-Setup -Options @('/DESKTOP=1','/AUTOSTART=0')
    Assert-Installed
    Write-Output '通过：恢复桌面快捷方式、关闭自启'
    $mutex = [Threading.Mutex]::new($false, "Local\$id.SingleInstance")
    try {
        $process = Start-Process -FilePath $setup -ArgumentList @('/S',"/D=$installed") -WindowStyle Hidden -PassThru
        if (-not $process.WaitForExit(30000) -or $process.ExitCode -eq 0) { throw '运行中的程序未阻止覆盖安装' }
        Assert-Installed
        Write-Output '通过：运行中拒绝覆盖程序'
    } finally { $mutex.Dispose() }
    $legacyMutex = [Threading.Mutex]::new($false, "Local\$id.Legacy")
    try {
        $process = Start-Process -FilePath $setup -ArgumentList @('/S',"/D=$installed") -WindowStyle Hidden -PassThru
        if (-not $process.WaitForExit(30000) -or $process.ExitCode -eq 0) { throw '旧版单实例未阻止覆盖安装' }
        Assert-Installed
        Write-Output '通过：旧版单实例存在时拒绝覆盖程序'
    } finally { $legacyMutex.Dispose() }
    Run-Setup -Options @('/AUTOSTART=1')
    Assert-Installed -AutoStart $true
    Set-Content -LiteralPath (Join-Path $installed 'user-file.txt') -Value 'keep-extra-file'
    # 使用原安装路径运行原生卸载器，只操作本测试的独立产品标识。
    $process = Start-Process -FilePath (Join-Path $installed 'Uninstall.exe') -ArgumentList @('/S',"_?=$installed") -WindowStyle Hidden -PassThru
    if (-not $process.WaitForExit(30000) -or $process.ExitCode -ne 0) { throw '卸载失败或超时' }
    if ((Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath (Join-Path $installed 'xiyu.exe'))) { throw '卸载残留程序或注册信息' }
    if ((Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue).$id) { throw '卸载残留自启项' }
    if (-not (Test-Path -LiteralPath (Join-Path $installed 'user-file.txt'))) { throw '卸载误删额外文件' }
    if ((Get-Content -LiteralPath $sentinel -Raw).Trim() -ne 'keep-user-data') { throw '卸载误删用户数据' }
    Write-Output '通过：原生卸载、保留用户数据和额外文件'
    # 选了装着其他软件的共享文件夹：自动装进其中的专用子文件夹，登记大小只算岛仔自己的文件。
    $shared = Join-Path $root 'shared apps'
    New-Item -ItemType Directory -Path (Join-Path $shared 'Other App') -Force | Out-Null
    [IO.File]::WriteAllBytes((Join-Path $shared 'Other App\big.bin'), (New-Object byte[] (40MB)))
    Set-Content -LiteralPath (Join-Path $shared 'other.txt') -Value 'other-software'
    $installed = Join-Path $shared $id
    $process = Start-Process -FilePath $setup -ArgumentList @('/S',"/D=$shared") -WindowStyle Hidden -PassThru
    if (-not $process.WaitForExit(30000) -or $process.ExitCode -ne 0) { throw '共享文件夹安装失败或超时' }
    Assert-Installed
    if (Test-Path -LiteralPath (Join-Path $shared 'xiyu.exe')) { throw '程序被直接装进了共享文件夹' }
    if ((Get-ItemProperty -LiteralPath $key).EstimatedSize -ge 40000) { throw '登记大小把共享文件夹里的其他软件算了进去' }
    Write-Output '通过：共享文件夹自动建立专用子文件夹、登记大小只算岛仔'
    Run-Setup -UseRegisteredPath
    Assert-Installed
    Write-Output '通过：专用子文件夹原地升级'
    $process = Start-Process -FilePath (Join-Path $installed 'Uninstall.exe') -ArgumentList @('/S',"_?=$installed") -WindowStyle Hidden -PassThru
    if (-not $process.WaitForExit(30000) -or $process.ExitCode -ne 0) { throw '共享文件夹卸载失败或超时' }
    if (-not (Test-Path -LiteralPath (Join-Path $shared 'other.txt')) -or -not (Test-Path -LiteralPath (Join-Path $shared 'Other App\big.bin'))) { throw '卸载误删共享文件夹里的其他软件' }
    Write-Output '通过：卸载不影响共享文件夹里的其他软件'
} finally {
    # 清理本测试的独立安装，避免失败时残留桌面快捷方式和自启项。
    if (Test-Path -LiteralPath $key) {
        $cleanupDirectory = (Get-ItemProperty -LiteralPath $key).InstallLocation
        $defaultDirectory = Join-Path $env:LOCALAPPDATA "Programs\$id"
        if ($cleanupDirectory -ne $installed -and $cleanupDirectory -ne $defaultDirectory -and $cleanupDirectory -ne (Join-Path $root "shared apps\$id")) { throw '测试清理目录超出预期范围' }
        $cleanup = Start-Process -FilePath (Join-Path $cleanupDirectory 'Uninstall.exe') -ArgumentList @('/S',"_?=$cleanupDirectory") -WindowStyle Hidden -PassThru
        $null = $cleanup.WaitForExit(30000)
    }
    if (-not (Test-Path -LiteralPath $key)) {
        Remove-Item -LiteralPath $sentinel
        Remove-Item -LiteralPath $data
    }
}
