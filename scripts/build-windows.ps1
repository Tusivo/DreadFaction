# Builds the standalone Windows exe into target\dist, and the installer when Inno Setup 6 is there.
# .github/workflows/release.yml runs this too.
# Needs: rustup (stable, MSVC), Visual Studio Build Tools with a Windows SDK, git.
# Usage:  pwsh scripts/build-windows.ps1
# The app only installs updates signed by the private half of release-public-key.txt.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Set-Location $root

function Invoke-Checked([string] $what) {
    if ($LASTEXITCODE -ne 0) { throw "$what failed with exit code $LASTEXITCODE" }
}

$env:TEAMS_RELEASE_PUBLIC_KEY = (Get-Content -Raw (Join-Path $root 'release-public-key.txt')).Trim()

# gpui-pre-windows with the patches from scripts/gpui-windows-patches.
$metadata = cargo metadata --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json -AsHashtable
Invoke-Checked 'cargo metadata'
$manifest = ($metadata.packages | Where-Object { $_.name -eq 'gpui-pre-windows' } | Select-Object -First 1).manifest_path
$patched = Join-Path $root 'target\patched\gpui-pre-windows'
if (Test-Path $patched) { Remove-Item -Recurse -Force $patched }
New-Item -ItemType Directory -Force (Split-Path $patched) | Out-Null
Copy-Item -Recurse (Split-Path $manifest) $patched
Get-ChildItem -Recurse -File $patched | ForEach-Object { $_.IsReadOnly = $false }
foreach ($patch in Get-ChildItem (Join-Path $root 'scripts\gpui-windows-patches\*.patch')) {
    # --directory keeps git apply working although the copy sits inside this repository.
    git apply --directory=target/patched/gpui-pre-windows -p1 $patch.FullName
    Invoke-Checked "patch $($patch.Name)"
}

# The background-effect runtime, embedded into the exe.
Push-Location (Join-Path $root 'tools\onnxruntime-dll')
$env:RUSTFLAGS = '-C target-feature=-crt-static'
cargo build --release
$dllExit = $LASTEXITCODE
Remove-Item Env:RUSTFLAGS
Pop-Location
if ($dllExit -ne 0) { throw "onnxruntime.dll build failed with exit code $dllExit" }
$env:CALLING_ONNXRUNTIME_DLL = (Join-Path $root 'tools\onnxruntime-dll\target\release\onnxruntime.dll') -replace '\\', '/'

# The path override rewrites Cargo.lock, so put the committed one back afterwards.
$lock = [IO.File]::ReadAllBytes((Join-Path $root 'Cargo.lock'))
$patchedForCargo = $patched -replace '\\', '/'
cargo build -p app --release --config "patch.crates-io.gpui-pre-windows.path='$patchedForCargo'"
$appExit = $LASTEXITCODE
[IO.File]::WriteAllBytes((Join-Path $root 'Cargo.lock'), $lock)
if ($appExit -ne 0) { throw "app build failed with exit code $appExit" }
$version = ($metadata.packages | Where-Object { $_.name -eq 'app' } | Select-Object -First 1).version
$dist = Join-Path $root 'target\dist'
New-Item -ItemType Directory -Force $dist | Out-Null
$exe = Join-Path $dist "DreadFaction-$version-windows-amd64.exe"
Copy-Item -Force (Join-Path $root 'target\release\teams.exe') $exe
Get-Item $exe | Select-Object FullName, Length

$iscc = @(${env:ProgramFiles(x86)}, $env:ProgramFiles, (Join-Path $env:LOCALAPPDATA 'Programs')) |
    Where-Object { $_ } |
    ForEach-Object { Join-Path $_ 'Inno Setup 6\ISCC.exe' } |
    Where-Object { Test-Path $_ } |
    Select-Object -First 1
if ($iscc) {
    & $iscc /Qp "/DAppVersion=$version" "/DSourceExe=$exe" (Join-Path $root 'scripts\installer.iss')
    Invoke-Checked 'installer'
} elseif ($env:CI) {
    throw 'Inno Setup 6 is missing, so there is no installer'
} else {
    Write-Host 'Inno Setup 6 not found: no installer built'
}
