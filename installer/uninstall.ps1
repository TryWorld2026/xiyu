$ErrorActionPreference='Stop'
$installDir=[System.IO.Path]::GetFullPath((Join-Path $env:LOCALAPPDATA 'Programs\Xiyu'))
if([System.IO.Path]::GetFullPath($PSScriptRoot) -ne $installDir){throw '卸载脚本只能在汐屿安装目录中运行。'}
$exePath=Join-Path $installDir 'xiyu.exe'
Get-Process xiyu -ErrorAction SilentlyContinue | Where-Object {$_.Path -eq $exePath} | ForEach-Object {
    $null=$_.CloseMainWindow();if(-not $_.WaitForExit(3000)){Stop-Process -Id $_.Id}
}
$shell=New-Object -ComObject WScript.Shell
$links=@((Join-Path $shell.SpecialFolders.Item('Desktop') '汐屿.lnk'),(Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\汐屿.lnk'),(Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\汐屿设置.lnk'),(Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\收集汐屿诊断.lnk'))
foreach($path in $links){if((Test-Path -LiteralPath $path) -and $shell.CreateShortcut($path).TargetPath -eq $exePath){Remove-Item -LiteralPath $path}}
$runKey='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
# The tray keeps the upstream value name to adopt an existing login entry.
# Only remove it when it launches this Xiyu installation.
$runProps=Get-ItemProperty -Path $runKey -ErrorAction SilentlyContinue
if($runProps -and $runProps.Daozai -like ('*'+$exePath+'*')){Remove-ItemProperty -Path $runKey -Name Daozai -ErrorAction SilentlyContinue}
Remove-Item -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Xiyu' -ErrorAction SilentlyContinue
foreach($name in @('xiyu.exe','xiyu-previous.exe','THIRD_PARTY_NOTICES.txt','LICENSE','uninstall.ps1','收集汐屿诊断.cmd','scripts\collect-diagnostics.ps1')){
    $path=Join-Path $installDir $name;if(Test-Path -LiteralPath $path){Remove-Item -LiteralPath $path}
}
$tools=Join-Path $installDir 'scripts'
if((Test-Path -LiteralPath $tools) -and -not(Get-ChildItem -LiteralPath $tools -Force)){Remove-Item -LiteralPath $tools}
if(-not(Get-ChildItem -LiteralPath $installDir -Force)){Remove-Item -LiteralPath $installDir}
Write-Output '汐屿已卸载。待办、饮水记录和设置仍保存在本机用户数据目录中。'
