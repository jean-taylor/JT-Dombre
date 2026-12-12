$ErrorActionPreference = 'Stop'

Write-Host 'Building Hybrid Synth v0.0.1 for Windows x64 (CLAP only)...'

if (-not (Get-Command rustc -ErrorAction SilentlyContinue)) {
    throw 'Rust is not installed. Install Rust stable with rustup.rs, then reopen PowerShell.'
}

rustup target add x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw 'Could not install the Windows x64 Rust target.' }

cargo build --release --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed. Copy the full error output when asking for help.' }

$source = 'target\x86_64-pc-windows-msvc\release\hybrid_synth.dll'
$destination = 'HybridSynth.clap'
if (-not (Test-Path $source)) { throw "Build completed but expected binary was not found: $source" }
Copy-Item $source $destination -Force
Write-Host "Done: $destination"
Write-Host 'Copy it to %LOCALAPPDATA%\Programs\Common\CLAP or add this folder in Lemon Studio > Settings > Plugins.'
