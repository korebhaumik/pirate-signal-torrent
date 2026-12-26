# Build the player's FFmpeg libraries with Visual C++. The recipe itself is
# shared with macOS in build-ffmpeg.sh and needs a POSIX shell from MSYS2.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$msys = if ($env:MSYS2_ROOT) { $env:MSYS2_ROOT } else { 'C:\msys64' }
$bash = Join-Path $msys 'usr\bin\bash.exe'
if (-not (Test-Path (Join-Path $msys 'usr\bin\make.exe'))) {
    throw "MSYS2 with make is required to build FFmpeg. Install it from https://www.msys2.org, run 'pacman -S make diffutils' in its shell, and set MSYS2_ROOT if it is not in C:\msys64."
}
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$studio = if (Test-Path $vswhere) {
    & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
}
if (-not $studio) { throw 'Visual Studio Build Tools with Desktop development with C++ are required.' }

$saved = @{}
Get-ChildItem env: | ForEach-Object { $saved[$_.Name] = $_.Value }
try {
    # Take over the compiler's environment for the script, then restore ours.
    $setup = Join-Path $studio 'VC\Auxiliary\Build\vcvars64.bat'
    cmd /c "`"$setup`" >nul && set" | ForEach-Object {
        $name, $value = $_ -split '=', 2
        if ($name) { Set-Item -LiteralPath "env:$name" -Value $value }
    }
    & $bash ((Join-Path $PSScriptRoot 'build-ffmpeg.sh') -replace '\\', '/')
    if ($LASTEXITCODE -ne 0) { throw 'Building FFmpeg failed.' }
}
finally {
    Get-ChildItem env: | Where-Object { -not $saved.ContainsKey($_.Name) } | ForEach-Object { Remove-Item -LiteralPath "env:$($_.Name)" }
    $saved.GetEnumerator() | ForEach-Object { Set-Item -LiteralPath "env:$($_.Key)" -Value $_.Value }
}
