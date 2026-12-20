param(
    [string]$OutDir = (Join-Path $PSScriptRoot "..\..\target\installer-shell"),
    [string]$EnginePath = "",
    [string]$AppExe = "",
    [string]$MakeNSIS = "",
    [string]$AppVersion = "1.0.0-preview.11",
    [string]$AppFileVersion = "1.0.0.0"
)
$ErrorActionPreference = "Stop"
$shell = (Resolve-Path $PSScriptRoot).Path
$tide = (Resolve-Path (Join-Path $shell "..\..")).Path
$OutDir = [IO.Path]::GetFullPath($OutDir)
New-Item -ItemType Directory -Force $OutDir | Out-Null
$ico = Join-Path $tide "assets\xiyu.ico"
$framework = Join-Path $env:WINDIR "Microsoft.NET\Framework64\v4.0.30319"
$csc = Join-Path $framework "csc.exe"
if (-not (Test-Path $csc)) { throw "The .NET Framework 4.x x64 C# compiler was not found at $csc" }
$fw = Join-Path $framework "WPF"
$engine = Join-Path $OutDir "installer-engine.exe"
if ($EnginePath) {
    $resolvedEngine = (Resolve-Path -LiteralPath $EnginePath).Path
    if ($resolvedEngine -ne $engine) { Copy-Item -LiteralPath $resolvedEngine -Destination $engine -Force }
} elseif (-not (Test-Path $engine)) {
    # setup.nsi embeds a built xiyu.exe. Supply one with -AppExe, or reuse a
    # previously built engine with -EnginePath. Shell-only work needs neither.
    if (-not $AppExe) { throw "Provide -AppExe (a built xiyu.exe) to build the embedded installer engine, or -EnginePath to reuse an existing engine." }
    $source = (Resolve-Path -LiteralPath $AppExe).Path
    if (-not $MakeNSIS) { $MakeNSIS = $env:MAKENSIS }
    if (-not $MakeNSIS) { $cmd = Get-Command makensis.exe -ErrorAction SilentlyContinue; if ($cmd) { $MakeNSIS = $cmd.Source } }
    if (-not $MakeNSIS) { throw "NSIS was not found. Pass -MakeNSIS or set MAKENSIS. See scripts/get-nsis.ps1 for the pinned toolchain." }
    $mk = (Resolve-Path -LiteralPath $MakeNSIS).Path
    & $mk /V2 /WX "/DAPP_VERSION=$AppVersion" "/DAPP_FILE_VERSION=$AppFileVersion" "/DPROJECT_DIR=$tide" "/DSOURCE_EXE=$source" "/DOUTPUT_FILE=$engine" (Join-Path $tide "installer\setup.nsi")
    if ($LASTEXITCODE -ne 0) { throw "Engine build failed" }
}
$out = Join-Path $OutDir "Xiyu-Setup-lab.exe"
$refs = @("/r:System.dll", "/r:System.Core.dll", "/r:System.Drawing.dll", "/r:System.Windows.Forms.dll",
    "/r:$fw\WindowsBase.dll", "/r:$fw\PresentationCore.dll", "/r:$fw\PresentationFramework.dll", "/r:System.Xaml.dll")
& $csc /nologo /target:winexe /optimize+ "/out:$out" /codepage:65001 `
    "/resource:$ico,Xiyu.Icon.ico" "/resource:$shell\assets\xiyu-display.ttf,Xiyu.Display.ttf" `
    "/resource:$engine,Xiyu.Engine.exe" "/win32icon:$ico" "/win32manifest:$shell\app.manifest" `
    @refs "$shell\Program.cs" "$shell\Properties.cs"
if ($LASTEXITCODE -ne 0) { throw "Shell build failed" }
"Built $out ($((Get-Item $out).Length) bytes)"
