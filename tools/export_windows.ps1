$ErrorActionPreference = 'Stop'

$ProjectRoot = Split-Path -Parent $PSScriptRoot
$OutputPath = if ($args.Count -gt 0) {
    if ([System.IO.Path]::IsPathRooted($args[0])) {
        [System.IO.Path]::GetFullPath($args[0])
    } else {
        [System.IO.Path]::GetFullPath((Join-Path $ProjectRoot $args[0]))
    }
} else {
    Join-Path $ProjectRoot 'dist\numeria-windows-x86_64'
}

Push-Location $ProjectRoot
try {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo build failed with exit code $LASTEXITCODE"
    }

    New-Item -ItemType Directory -Force -Path $OutputPath | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $OutputPath 'projects\default') | Out-Null
    Copy-Item 'target\release\numeria.exe' (Join-Path $OutputPath 'numeria.exe') -Force
    Copy-Item 'README.md' (Join-Path $OutputPath 'README.md') -Force
    Copy-Item 'LUA_GRAPHICS_GUIDE.md' (Join-Path $OutputPath 'LUA_GRAPHICS_GUIDE.md') -Force
    New-Item -ItemType Directory -Force -Path (Join-Path $OutputPath 'licenses') | Out-Null
    Copy-Item 'assets\fonts\OFL-IBM-Plex-Mono.txt' (Join-Path $OutputPath 'licenses\OFL-IBM-Plex-Mono.txt') -Force
    Copy-Item 'projects\default\scenes' (Join-Path $OutputPath 'projects\default\scenes') -Recurse -Force
    Copy-Item 'projects\default\scripts' (Join-Path $OutputPath 'projects\default\scripts') -Recurse -Force
    New-Item -ItemType Directory -Force -Path (Join-Path $OutputPath 'projects\default\save') | Out-Null

    @'
Numeria Engine for Windows

Run run.ps1 from this folder. The Windows audio backend uses the built-in
Windows multimedia player. Linux-only tools such as aplay are not required.

Controls and Lua scripting documentation are in README.md and
LUA_GRAPHICS_GUIDE.md.
'@ | Set-Content -Encoding utf8 (Join-Path $OutputPath 'README-Windows.txt')

    @'
Set-Location $PSScriptRoot
& .\numeria.exe @args
exit $LASTEXITCODE
'@ | Set-Content -Encoding utf8 (Join-Path $OutputPath 'run.ps1')

    $ArchivePath = "$OutputPath.zip"
    Compress-Archive -Path (Join-Path $OutputPath '*') -DestinationPath $ArchivePath -Force
    Write-Output "Windows package created: $ArchivePath"
}
finally {
    Pop-Location
}
