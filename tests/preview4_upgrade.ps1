param(
    [Parameter(Mandatory=$true)][string]$OldExe,
    [Parameter(Mandatory=$true)][string]$NewExe,
    [Parameter(Mandatory=$true)][string]$NsisCompiler,
    [string]$OldVersion = '1.0.0-preview.3',
    [string]$NewVersion = '1.0.0-preview.4',
    [string]$WorkRoot = 'C:\xiyu-target\preview4-upgrade-lab'
)

# Compile the real NSIS engine against the two shipped xiyu.exe binaries, but
# use a unique product id for every test resource. The public installer's
# default id, uninstall entry and autostart slot are never touched.
$ErrorActionPreference = 'Stop'
$project = Split-Path $PSScriptRoot -Parent
$old = (Resolve-Path -LiteralPath $OldExe).Path
$new = (Resolve-Path -LiteralPath $NewExe).Path
$makensis = (Resolve-Path -LiteralPath $NsisCompiler).Path
$WorkRoot = [IO.Path]::GetFullPath($WorkRoot)
$runId = Get-Date -Format 'yyyyMMdd-HHmmss'
$run = Join-Path $WorkRoot $runId
$root = Join-Path $run 'runtime'
$id = 'XiyuUpgradeTest' + [Guid]::NewGuid().ToString('N').Substring(0, 16)
$name = $id
$installed = Join-Path $root 'installed files'
$data = Join-Path $root 'user-data'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\' + $id
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$scripts = Join-Path $run 'evidence'

function Assert-True {
    param([bool]$Condition, [string]$Message)
    if (-not $Condition) { throw $Message }
}

function Get-Sha256 {
    param([string]$Path)
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Build-TestInstaller {
    param([string]$SourceExe, [string]$Version, [string]$Output)
    & $makensis /V2 /WX "/DAPP_ID=$id" "/DAPP_NAME=$name" "/DAUTOSTART_VALUE=$id" "/DLEGACY_MUTEX_NAME=$id.Legacy" "/DAPP_VERSION=$Version" '/DAPP_FILE_VERSION=1.0.0.0' "/DPROJECT_DIR=$project" "/DSOURCE_EXE=$SourceExe" "/DOUTPUT_FILE=$Output" (Join-Path $project 'installer\setup.nsi')
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $Output)) { throw "Could not build isolated installer for $Version" }
}

function Invoke-Setup {
    param([string]$Installer, [int]$ExpectedExit = 0)
    $p = Start-Process -FilePath $Installer -ArgumentList @('/S', '/DESKTOP=0', '/AUTOSTART=0', "/D=$installed") -WindowStyle Hidden -PassThru
    if (-not $p.WaitForExit(45000)) { throw 'Installer timed out' }
    if ($p.ExitCode -ne $ExpectedExit) { throw "Installer exit $($p.ExitCode), expected $ExpectedExit" }
}

function Assert-Installed {
    param([string]$ExpectedVersion, [string]$ExpectedBinary)
    $entry = Get-ItemProperty -LiteralPath $key
    Assert-True ($entry.DisplayVersion -eq $ExpectedVersion) "DisplayVersion is $($entry.DisplayVersion), expected $ExpectedVersion"
    Assert-True ($entry.InstallLocation -eq $installed) 'InstallLocation does not match the isolated directory'
    $actual = Get-Sha256 (Join-Path $installed 'xiyu.exe')
    $expected = Get-Sha256 $ExpectedBinary
    Assert-True ($actual -eq $expected) "Installed xiyu.exe does not match $ExpectedVersion"
    Assert-True (Test-Path -LiteralPath (Join-Path $installed 'Uninstall.exe')) 'Uninstaller is missing'
    Assert-True (Test-Path -LiteralPath (Join-Path $installed 'THIRD_PARTY_NOTICES.txt')) 'Third-party notices are missing'
    Assert-True (Test-Path -LiteralPath (Join-Path $installed 'LICENSE')) 'License is missing'
    $desktop = Join-Path ([Environment]::GetFolderPath('Desktop')) ($name + '.lnk')
    Assert-True (-not (Test-Path -LiteralPath $desktop)) 'Unexpected desktop shortcut'
    $run = Get-ItemProperty -LiteralPath $runKey -ErrorAction SilentlyContinue
    Assert-True (-not ($run -and $run.PSObject.Properties[$id])) 'Unexpected autostart value'
}

function Assert-Data {
    foreach ($file in $seed.Keys) {
        $path = Join-Path $data $file
        Assert-True (Test-Path -LiteralPath $path) "User data missing: $file"
        Assert-True ((Get-Sha256 $path) -eq $seed[$file]) "User data changed: $file"
    }
    $extra = Join-Path $installed 'user-extra.txt'
    Assert-True (Test-Path -LiteralPath $extra) 'Installer removed a user file from the installation directory'
    Assert-True ((Get-Content -LiteralPath $extra -Raw).Trim() -eq 'keep-install-side-user-file') 'Install-side user file changed'
}

function Write-Step {
    param([string]$Text)
    Write-Output $Text
    Add-Content -LiteralPath (Join-Path $scripts 'steps.txt') -Value $Text -Encoding UTF8
}

New-Item -ItemType Directory -Path $root, $data, $scripts -Force | Out-Null
if (Test-Path -LiteralPath $key) { throw "Unexpected pre-existing test registry key: $key" }
$oldSetup = Join-Path $run 'old-engine.exe'
$newSetup = Join-Path $run 'new-engine.exe'
$seed = [ordered]@{
    'settings.txt' = $null
    'notes.json' = $null
    'water.jsonl' = $null
}
[IO.File]::WriteAllText((Join-Path $data 'settings.txt'), "skin=cream`nsettings_theme=light`nauto_update=0`n", [Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText((Join-Path $data 'notes.json'), '{"sentinel":"preview-upgrade-user-note"}', [Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText((Join-Path $data 'water.jsonl'), '{"milliliters":240,"label":"upgrade-sentinel"}', [Text.UTF8Encoding]::new($false))
foreach ($file in @($seed.Keys)) { $seed[$file] = Get-Sha256 (Join-Path $data $file) }
$oldHash = Get-Sha256 $old
$newHash = Get-Sha256 $new
Assert-True ($oldHash -ne $newHash) 'Old and new xiyu.exe are identical'

try {
    Build-TestInstaller -SourceExe $old -Version $OldVersion -Output $oldSetup
    Build-TestInstaller -SourceExe $new -Version $NewVersion -Output $newSetup
    Write-Step "PASS compile isolated native engines (old=$oldHash new=$newHash)"

    Invoke-Setup $oldSetup
    Assert-Installed $OldVersion $old
    Write-Step "PASS fresh install preview.3, registry and binary hashes match"

    [IO.File]::WriteAllText((Join-Path $installed 'user-extra.txt'), "keep-install-side-user-file`n", [Text.UTF8Encoding]::new($false))
    Assert-Data
    Write-Step 'PASS seeded user data and install-side user file'

    $mutex = [Threading.Mutex]::new($false, "Local\$id.SingleInstance")
    try {
        # setup.nsi cancels a second install while its application mutex exists.
        Invoke-Setup $newSetup 2
        Assert-Installed $OldVersion $old
        Assert-Data
        Write-Step 'PASS running-instance guard: upgrade refused, preview.3 binary/registry/data unchanged'
    } finally { $mutex.Dispose() }

    Invoke-Setup $newSetup
    Assert-Installed $NewVersion $new
    Assert-Data
    Write-Step 'PASS in-place overwrite upgrade to preview.4, user data unchanged'

    Invoke-Setup $oldSetup
    Assert-Installed $OldVersion $old
    Assert-Data
    Write-Step 'PASS rollback by reinstalling preview.3, old binary restored, user data unchanged'

    Invoke-Setup $newSetup
    Assert-Installed $NewVersion $new
    Assert-Data
    Write-Step 'PASS re-upgrade to preview.4 before uninstall'

    $uninstaller = Join-Path $installed 'Uninstall.exe'
    # Normal silent uninstall: NSIS copies the uninstaller to TEMP, removes the
    # installed tree, then the temporary copy deletes itself. Poll for that
    # cleanup instead of assuming the launcher process alone is the last one.
    $p = Start-Process -FilePath $uninstaller -ArgumentList '/S' -WindowStyle Hidden -PassThru
    if (-not $p.WaitForExit(45000)) { throw 'Uninstaller timed out' }
    Assert-True ($p.ExitCode -eq 0) "Uninstaller exit $($p.ExitCode)"
    $deadline = (Get-Date).AddSeconds(15)
    while ((Get-Date) -lt $deadline) {
        if (-not (Test-Path -LiteralPath $key) -and
            -not (Test-Path -LiteralPath (Join-Path $installed 'xiyu.exe')) -and
            -not (Test-Path -LiteralPath (Join-Path $installed 'Uninstall.exe'))) { break }
        Start-Sleep -Milliseconds 150
    }
    Assert-True (-not (Test-Path -LiteralPath $key)) 'Uninstall left registry entry'
    Assert-True (-not (Test-Path -LiteralPath (Join-Path $installed 'xiyu.exe'))) 'Uninstall left xiyu.exe'
    Assert-True (-not (Test-Path -LiteralPath (Join-Path $installed 'Uninstall.exe'))) 'Uninstall left Uninstall.exe'
    Assert-True (-not (Test-Path -LiteralPath (Join-Path $installed 'THIRD_PARTY_NOTICES.txt'))) 'Uninstall left notices'
    Assert-Data
    $leftovers = @(Get-ChildItem -LiteralPath (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs') -Filter "*$id*.lnk" -ErrorAction SilentlyContinue)
    Assert-True ($leftovers.Count -eq 0) 'Uninstall left test Start Menu shortcuts'
    Write-Step 'PASS uninstall removes program and registration, preserves user data and extra file'

    @{
        testId = $id
        installedDirectory = $installed
        dataDirectory = $data
        oldVersion = $OldVersion
        newVersion = $NewVersion
        oldExeSha256 = $oldHash
        newExeSha256 = $newHash
        results = @('compile isolated engines', 'fresh install preview.3', 'running guard preserves preview.3', 'overwrite upgrade to preview.4', 'rollback to preview.3', 're-upgrade to preview.4', 'uninstall retains user data')
    } | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $scripts 'result.json') -Encoding UTF8
} finally {
    if (Test-Path -LiteralPath $key) {
        $cleanupDirectory = (Get-ItemProperty -LiteralPath $key).InstallLocation
        if ($cleanupDirectory -ne $installed) { throw 'Cleanup refused: unexpected install directory' }
        $cleanup = Start-Process -FilePath (Join-Path $cleanupDirectory 'Uninstall.exe') -ArgumentList @('/S', "_?=$cleanupDirectory") -WindowStyle Hidden -PassThru
        $null = $cleanup.WaitForExit(30000)
    }
}
