# Downloads the WebRTC libraries the calling code links against, and stops unless the file is the
# expected one. webrtc-sys-build would otherwise download and unpack it unchecked.
#
# A new webrtc-sys-build can point at other libraries: take its WEBRTC_TAG and the SHA-256 that
# GitHub shows for the zip on that release, and update the three values below together.
param(
    [string]$Destination = $(Join-Path ([IO.Path]::GetTempPath()) 'webrtc'),
    # An already downloaded zip, to check and unpack instead of downloading.
    [string]$Zip
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$BuildCrate = '0.3.19'
$Tag = 'webrtc-89d790b'
$Sha256 = '5c2349c960bae4f06f71c102f58552d0d09c912a142811acfcadfb7c883cbf58'
$Name = 'win-x64-release'

$lock = Get-Content -Raw (Join-Path $PSScriptRoot '../Cargo.lock')
if ($lock -notmatch "name = `"webrtc-sys-build`"\r?\nversion = `"$([regex]::Escape($BuildCrate))`"") {
    throw "webrtc-sys-build is no longer $BuildCrate. Update the pinned WebRTC values in scripts/fetch-webrtc.ps1."
}

New-Item -ItemType Directory -Force $Destination | Out-Null
if (-not $Zip) {
    $Zip = Join-Path $Destination "webrtc-$Name.zip"
    Invoke-WebRequest "https://github.com/livekit/rust-sdks/releases/download/$Tag/webrtc-$Name.zip" `
        -OutFile $Zip -MaximumRetryCount 3 -RetryIntervalSec 5
}

$actual = (Get-FileHash -Algorithm SHA256 $Zip).Hash.ToLowerInvariant()
if ($actual -ne $Sha256) {
    throw "The WebRTC download is not the expected file.`nexpected $Sha256`ngot      $actual"
}

$unpacked = Join-Path $Destination $Name
if (Test-Path $unpacked) { Remove-Item -Recurse -Force $unpacked }
Expand-Archive $Zip -DestinationPath $Destination -Force
if (-not (Test-Path (Join-Path $unpacked 'webrtc.ninja'))) { throw "The WebRTC zip has no $Name folder" }

Write-Host "WebRTC checked and unpacked to $unpacked"
# webrtc-sys builds against this folder and downloads nothing.
if ($env:GITHUB_ENV) { "LK_CUSTOM_WEBRTC=$unpacked" >> $env:GITHUB_ENV }
