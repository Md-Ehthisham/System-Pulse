param([switch]$AppOnly)
$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
 cargo build --locked --release
 if ($LASTEXITCODE) { throw 'Rust build failed' }
 if (!$AppOnly) {
 $compiler=@("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe","$env:ProgramFiles\Inno Setup 6\ISCC.exe","${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe") | Where-Object {Test-Path $_} | Select-Object -First 1
 if (!$compiler) {throw 'Install Inno Setup 6'}
 & $compiler /Qp installer.iss
 if ($LASTEXITCODE) {throw 'Packaging failed'}
 }
} finally { Pop-Location }
