$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    cargo build --locked --release
    if ($LASTEXITCODE -ne 0) { throw "Release build failed" }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $out = Join-Path $PSScriptRoot 'Red-Iris-Raptor-DX12-InputFix.zip'
    $zip = [IO.Compression.ZipFile]::Open($out,[IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($file in 'target/release/RedRaptor.exe','LivelyInfo.json','thumbnail.jpg','LICENSE','THIRD-PARTY.txt') {
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,(Resolve-Path $file).Path,[IO.Path]::GetFileName($file))
        }
    } finally { $zip.Dispose() }
    Get-FileHash $out
} finally { Pop-Location }
