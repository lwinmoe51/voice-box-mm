$ErrorActionPreference = 'Stop'

$projectRoot = $PSScriptRoot
$tauriDir = Join-Path $projectRoot 'src-tauri'
$resourcesSource = Join-Path $tauriDir 'resources'
$portableRoot = Join-Path $projectRoot 'release-portable'
$releaseName = 'VoiceBoxMM-v2026.12.12-win64'
$stageDir = Join-Path $portableRoot $releaseName
$zipPath = Join-Path $portableRoot ($releaseName + '.zip')
$builtExe = Join-Path $tauriDir 'target\release\voice-box-mm.exe'

if (-not (Test-Path -LiteralPath (Join-Path $resourcesSource 'onnx\shoon\encoder.onnx'))) {
    throw "Required ONNX resources are missing from '$resourcesSource'."
}
if (-not (Test-Path -LiteralPath (Join-Path $resourcesSource 'espeak-ng\espeak-ng-data'))) {
    throw "Required eSpeak-NG data is missing from '$resourcesSource'."
}
if (-not (Test-Path -LiteralPath (Join-Path $resourcesSource 'onnxruntime.dll'))) {
    throw "Required ONNX Runtime DLL is missing from '$resourcesSource'."
}

Push-Location $tauriDir
try {
    & cargo tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) {
        throw "cargo tauri build --no-bundle failed with exit code $LASTEXITCODE."
    }
}
finally {
    Pop-Location
}

if (-not (Test-Path -LiteralPath $builtExe)) {
    throw "Release executable was not produced at '$builtExe'."
}

New-Item -ItemType Directory -Path $portableRoot -Force | Out-Null
$portableRootFull = [System.IO.Path]::GetFullPath($portableRoot).TrimEnd('\') + '\'
$stageDirFull = [System.IO.Path]::GetFullPath($stageDir)
if (-not $stageDirFull.StartsWith($portableRootFull, [System.StringComparison]::OrdinalIgnoreCase)) {
    throw "Refusing to replace a staging path outside '$portableRootFull'."
}
if (Test-Path -LiteralPath $stageDirFull) {
    Remove-Item -LiteralPath $stageDirFull -Recurse -Force
}
New-Item -ItemType Directory -Path $stageDirFull | Out-Null

Copy-Item -LiteralPath $builtExe -Destination (Join-Path $stageDirFull 'VoiceBoxMM.exe')
$resourcesDestination = Join-Path $stageDirFull 'resources'
New-Item -ItemType Directory -Path $resourcesDestination | Out-Null
Get-ChildItem -LiteralPath $resourcesSource -Force | Copy-Item -Destination $resourcesDestination -Recurse -Force
Copy-Item -LiteralPath (Join-Path $resourcesSource 'onnxruntime.dll') -Destination $stageDirFull
Copy-Item -LiteralPath (Join-Path $resourcesSource 'LICENSE') -Destination $stageDirFull
Copy-Item -LiteralPath (Join-Path $resourcesSource 'NOTICE') -Destination $stageDirFull
Copy-Item -LiteralPath (Join-Path $projectRoot 'README.md') -Destination $stageDirFull
$assetsSource = Join-Path $projectRoot 'assets'
if (Test-Path -LiteralPath (Join-Path $assetsSource 'voice-box-mm.png')) {
    Copy-Item -LiteralPath $assetsSource -Destination $stageDirFull -Recurse -Force
}

$webViewLoaderRoot = Join-Path $tauriDir 'target\release\build\webview2-com-sys'
$webViewLoader = Get-ChildItem -LiteralPath $webViewLoaderRoot -Filter 'WebView2Loader.dll' -File -Recurse -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match '[\\/]x64[\\/]WebView2Loader\.dll$' } |
    Sort-Object -Property LastWriteTime -Descending |
    Select-Object -First 1
if ($webViewLoader) {
    Copy-Item -LiteralPath $webViewLoader.FullName -Destination (Join-Path $stageDirFull 'WebView2Loader.dll')
}

if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}
Compress-Archive -LiteralPath $stageDirFull -DestinationPath $zipPath -CompressionLevel Optimal
Write-Output "Portable release folder: $stageDirFull"
Write-Output "Portable release ZIP:    $zipPath"
