<#
  TranslateAI derleme betiği / build script

  Gerekenler: Rust (MSVC), Visual Studio 2022 Build Tools (C++ ve CMake),
  Vulkan SDK (VULKAN_SDK) ve libclang (LIBCLANG_PATH).
  -NoGpu ile Vulkan gerekmez; motorlar yalnızca işlemciyi kullanır.

  .\build.ps1            sürüm derlemesi → dist\TranslateAI-<sürüm>\
  .\build.ps1 -Test      önce testleri çalıştırır
#>
param(
    [switch]$NoGpu,
    [switch]$Test,
    # Kısa bir yol olmalı: Vulkan gölgelendiricileri uzun yollarda Windows sınırını aşar.
    [string]$TargetDir = "$env:USERPROFILE\.tai-build"
)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

function Assert-Tool($ok, $message) { if (-not $ok) { Write-Host $message -ForegroundColor Red; exit 1 } }

# Yerel komutların stderr çıktısı hata sayılmasın; yalnızca çıkış koduna bakılır.
function Invoke-Cargo {
    $ErrorActionPreference = 'Continue'
    & cargo @args
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

# Visual Studio ortamı
if (-not $env:VCToolsInstallDir) {
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    Assert-Tool (Test-Path $vswhere) 'Visual Studio 2022 Build Tools bulunamadı.'
    $vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    $env:PATH = "$(Split-Path $vswhere);$env:PATH"
    Assert-Tool $vs 'Visual Studio C++ araçları kurulu değil.'
    & cmd /c "`"$vs\VC\Auxiliary\Build\vcvars64.bat`" >nul && set" | ForEach-Object {
        if ($_ -match '^([^=]+)=(.*)$') { Set-Item -LiteralPath "env:$($Matches[1])" -Value $Matches[2] }
    }
}
Assert-Tool (Get-Command cargo -ErrorAction SilentlyContinue) 'Rust (cargo) bulunamadı: https://rustup.rs'
Assert-Tool (Get-Command cmake -ErrorAction SilentlyContinue) 'CMake bulunamadı. Visual Studio kurulumundan "C++ CMake araçları"nı ekleyin.'
Assert-Tool ($env:LIBCLANG_PATH -and (Test-Path "$env:LIBCLANG_PATH\libclang.dll")) 'LIBCLANG_PATH, libclang.dll dosyasının klasörünü göstermeli.'
if (-not $NoGpu) {
    Assert-Tool ($env:VULKAN_SDK -and (Test-Path "$env:VULKAN_SDK\Bin\glslc.exe")) 'Vulkan SDK bulunamadı (VULKAN_SDK). İşlemci sürümü için: .\build.ps1 -NoGpu'
    $env:PATH = "$env:VULKAN_SDK\Bin;$env:PATH"
    $env:CMAKE_PREFIX_PATH = $env:VULKAN_SDK
}
if (Get-Command ninja -ErrorAction SilentlyContinue) { $env:CMAKE_GENERATOR = 'Ninja' }
$env:CARGO_TARGET_DIR = $TargetDir

# whisper-rs-sys 0.15 içindeki rte.glsl iki kez eklenince yeni glslc hata verir; koruma satırı eklenmiş kopya kullanılır.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$patched = "$TargetDir\patched\whisper-rs-sys"
$shader = "$patched\whisper.cpp\ggml\src\ggml-vulkan\vulkan-shaders\rte.glsl"
if (-not (Test-Path $shader)) {
    # Cargo.lock yamalı kopyayı gösterdiği için özgün paket ayrı, geçici bir projeyle indirilir.
    $fetch = "$TargetDir\patched\fetch"
    New-Item -ItemType Directory -Force "$fetch\src" | Out-Null
    [IO.File]::WriteAllText("$fetch\src\lib.rs", '')
    [IO.File]::WriteAllText("$fetch\Cargo.toml", "[package]`nname = `"fetch`"`nversion = `"0.0.0`"`nedition = `"2021`"`n[dependencies]`nwhisper-rs-sys = `"=0.15.0`"`n[workspace]`n")
    Invoke-Cargo fetch --manifest-path "$fetch\Cargo.toml"
    $source = Get-ChildItem "$cargoHome\registry\src\*\whisper-rs-sys-0.15.0" -Directory | Select-Object -First 1
    Assert-Tool $source 'whisper-rs-sys 0.15.0 kaynağı bulunamadı.'
    Copy-Item $source.FullName $patched -Recurse
}
$text = [IO.File]::ReadAllText($shader)
if ($text -notmatch 'RTE_GLSL') {
    [IO.File]::WriteAllText($shader, "#ifndef RTE_GLSL`n#define RTE_GLSL`n" + $text.TrimEnd() + "`n#endif`n")
}
$patch = @('--config', "patch.crates-io.whisper-rs-sys.path='$($patched -replace '\\', '/')'")
$features = if ($NoGpu) { @('--no-default-features') } else { @() }

if ($Test) { Invoke-Cargo @patch test --locked -p translateai }
Invoke-Cargo @patch build --locked --release -p translateai-asr @features
Invoke-Cargo @patch build --locked --release -p translateai-llm @features
Invoke-Cargo @patch build --locked --release -p translateai

$version = [regex]::Match([IO.File]::ReadAllText("$PSScriptRoot\Cargo.toml"), '(?m)^version = "([^"]+)"').Groups[1].Value
$out = "$PSScriptRoot\dist\TranslateAI-$version"
New-Item -ItemType Directory -Force "$out\models\whisper" | Out-Null
foreach ($exe in 'TranslateAI.exe', 'translateai-asr.exe', 'translateai-llm.exe') { Copy-Item "$TargetDir\release\$exe" $out -Force }
Copy-Item "$PSScriptRoot\LICENSE" $out -Force
Write-Host "Hazır: $out" -ForegroundColor Green
