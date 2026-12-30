param(
    [switch]$SkipTests,
    [switch]$ReleaseBuild,
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$Dist = Join-Path $Root "dist"
$Staging = Join-Path $Dist "staging"
$InstallerDir = Join-Path $Root "installer"
$PythonRoot = (Get-Command python -ErrorAction Stop | Split-Path -Parent)

if ([string]::IsNullOrWhiteSpace($Version)) {
    $cargoToml = Get-Content (Join-Path $Root "Cargo.toml") -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        $Version = "0.1.0"
    }
}
$Version = $Version.TrimStart('v')
$env:RESONA_VERSION = $Version
if ($ReleaseBuild) {
    $env:RESONA_RELEASE_BUILD = "1"
} else {
    Remove-Item Env:RESONA_RELEASE_BUILD -ErrorAction SilentlyContinue
}

Write-Host "==> 1. Stopping running Resona instances..."
Stop-Process -Name "resona" -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 350

Set-Location $Root
if (-not $SkipTests) {
    Write-Host "==> 2. Running unit tests..."
    cargo test
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "==> 3. Building Resona release binary..."
cargo build --release --message-format=short
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "==> 4. Building Resona uninstaller & payload packer..."
$Placeholder = Join-Path $InstallerDir "payload.pmpak"
if (-not (Test-Path $Placeholder)) {
    [System.IO.File]::WriteAllBytes($Placeholder, @())
}
Push-Location $InstallerDir
cargo build --release --bin pack-payload --bin resona-uninstall --message-format=short
if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }
Pop-Location

Write-Host "==> 5. Staging standalone Resona application + portable Python runtime..."
New-Item -ItemType Directory -Force -Path $Dist | Out-Null
if (Test-Path $Staging) { Remove-Item $Staging -Recurse -Force }
New-Item -ItemType Directory -Path $Staging | Out-Null
New-Item -ItemType Directory -Path (Join-Path $Staging "assets") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $Staging "sidecar") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $Staging "python") | Out-Null

Copy-Item (Join-Path $Root "target\release\resona.exe") (Join-Path $Staging "resona.exe") -Force
Copy-Item (Join-Path $InstallerDir "target\release\resona-uninstall.exe") (Join-Path $Staging "Uninstall Resona.exe") -Force
Copy-Item (Join-Path $Root "assets\resona.ico") (Join-Path $Staging "assets\resona.ico") -Force
Copy-Item (Join-Path $Root "sidecar\ytm_bridge.py") (Join-Path $Staging "sidecar\ytm_bridge.py") -Force

foreach ($dll in @("vcruntime140.dll", "vcruntime140_1.dll")) {
    $srcDll = Join-Path $PythonRoot $dll
    if (Test-Path $srcDll) {
        Copy-Item $srcDll (Join-Path $Staging $dll) -Force
        Copy-Item $srcDll (Join-Path $Staging "python\$dll") -Force
    }
}
foreach ($pyFile in @("python.exe", "python3.dll", "LICENSE.txt")) {
    $srcPy = Join-Path $PythonRoot $pyFile
    if (Test-Path $srcPy) {
        Copy-Item $srcPy (Join-Path $Staging "python\$pyFile") -Force
    }
}
Get-ChildItem -Path $PythonRoot -Filter "python3*.dll" -File | Where-Object { $_.Name -match '^python3\d+\.dll$' } | ForEach-Object {
    Copy-Item $_.FullName (Join-Path $Staging "python\$($_.Name)") -Force
}

robocopy (Join-Path $PythonRoot "DLLs") (Join-Path $Staging "python\DLLs") /E /NFL /NDL /NJH /NJS /NC /NS /XF "tcl*.dll" "tk*.dll" "_tkinter*" "*.pdb" | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy DLLs failed: $LASTEXITCODE" }

robocopy (Join-Path $PythonRoot "Lib") (Join-Path $Staging "python\Lib") /E /NFL /NDL /NJH /NJS /NC /NS /XD "test" "idlelib" "tkinter" "ensurepip" "pydoc_data" "turtledemo" "unittest" "venv" "site-packages" "__pycache__" | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy Lib failed: $LASTEXITCODE" }

robocopy (Join-Path $Root ".venv\Lib\site-packages") (Join-Path $Staging "python\Lib\site-packages") /E /NFL /NDL /NJH /NJS /NC /NS /XD "__pycache__" "pip" "pip-*" | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy site-packages failed: $LASTEXITCODE" }

Write-Host "==> 6. Verifying isolated portable Python + sidecar..."
$env:PYTHONHOME = Join-Path $Staging "python"
$env:PYTHONNOUSERSITE = "1"
$env:PYTHONPATH = ""
$probeInput = '{"id":1,"method":"ping","params":{}}'
$probeOut = $probeInput | & (Join-Path $Staging "python\python.exe") -u (Join-Path $Staging "sidecar\ytm_bridge.py")
Remove-Item Env:PYTHONHOME, Env:PYTHONNOUSERSITE, Env:PYTHONPATH -ErrorAction SilentlyContinue
Write-Host "Sidecar probe output: $probeOut"
if ($probeOut -notmatch '"ok":\s*true') {
    throw "Isolated portable Python sidecar check failed!"
}

Write-Host "==> 7. Compressing installer payload..."
& (Join-Path $InstallerDir "target\release\pack-payload.exe") $Staging $Placeholder
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "==> 8. Building Resona-Setup-v$Version.exe..."
Push-Location $InstallerDir
cargo build --release --bin Resona-Setup --message-format=short
if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }
Pop-Location

$OutExe = Join-Path $Dist "Resona-Setup-v$Version.exe"
Copy-Item (Join-Path $InstallerDir "target\release\Resona-Setup.exe") $OutExe -Force
Remove-Item $Staging -Recurse -Force -ErrorAction SilentlyContinue
$sizeMb = [math]::Round((Get-Item $OutExe).Length / 1MB, 2)
Write-Host "SUCCESS! Installer created at: $OutExe ($sizeMb MB)"
