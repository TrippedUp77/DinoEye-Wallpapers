$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    blood check
    if ($LASTEXITCODE) { throw 'Blood check failed' }
    blood lint
    if ($LASTEXITCODE) { throw 'Blood lint failed' }
    $tempIR = Join-Path $env:TEMP ("raptor-ir-"+[guid]::NewGuid().ToString("N"))
    blood build --emit-ir -o $tempIR
    if ($LASTEXITCODE) { throw 'IR generation failed' }
    $ir = (Get-ChildItem "$tempIR/*.ll").FullName
    clang -O2 -ffp-contract=off -Wno-override-module @ir window.c assets.S -mwindows -o BloodRaptor.exe -lsynchronization -lws2_32 -lbcrypt -luserenv -lntdll -ladvapi32 -lshell32 -lole32 -lgdi32 -lopengl32 -luser32
    if ($LASTEXITCODE) { throw 'LLVM link failed' }
} finally { Pop-Location }
