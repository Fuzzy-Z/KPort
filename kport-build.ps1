# KPort engine: Sherex AMD 1.16.28 (its AMD translator, launcher, shaders) + VODKA 0.7.0 engine, GPL-3.0.
#   -Mode release : optimized for Zen 3 (Ryzen 5 5500X3D)                 -> target\release\vodka.exe
#   -Mode pgo-gen : instrumented build that records a profile while you play -> target\pgo-gen\vodka.exe
#   -Mode pgo-use : release + the recorded profile (Z:\kport-tools\pgo\*.profraw)
#   -Mode generic : any CPU with AVX2 (x86-64-v3), for the release package -> target-generic\release\vodka.exe
# Same compiler settings as Sherex's own CI (fat LTO, one codegen unit), plus target-cpu=znver3.
param([ValidateSet('release', 'pgo-gen', 'pgo-use', 'generic')][string]$Mode = 'release')
$ErrorActionPreference = 'Stop'
$src = $PSScriptRoot
$pgo = 'Z:\kport-tools\pgo'

$vcvars = 'Z:\kport-tools\BuildTools\VC\Auxiliary\Build\vcvars64.bat'
cmd /c "`"$vcvars`" >nul 2>nul && set" | ForEach-Object {
    if ($_ -match '^([^=]+)=(.*)$') { Set-Item -LiteralPath "env:$($Matches[1])" -Value $Matches[2] }
}
$commit = (git -C $src rev-parse --short=7 HEAD).Trim()
$env:VODKA_BUILD_ID = "kport-sherex116-vodka070-$commit-$Mode"
$env:CARGO_PROFILE_RELEASE_LTO = 'fat'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'
$flags = '-C target-cpu=znver3'
$target = Join-Path $src 'target'
switch ($Mode) {
    'pgo-gen' {
        New-Item -ItemType Directory -Force $pgo | Out-Null
        $flags += " -Cprofile-generate=$pgo"
        $target = Join-Path $src 'target-pgo-gen'
    }
    'generic' {
        $flags = '-C target-cpu=x86-64-v3'
        $target = Join-Path $src 'target-generic'
    }
    'pgo-use' {
        $sysroot = (rustc --print sysroot).Trim()
        $profdata = Get-ChildItem -Recurse -Filter llvm-profdata.exe (Join-Path $sysroot 'lib\rustlib') | Select-Object -First 1
        if (-not $profdata) { throw 'no llvm-profdata: rustup component add llvm-tools' }
        $raws = Get-ChildItem $pgo -Filter *.profraw
        if (-not $raws) { throw "no profile in ${pgo}: play with the pgo-gen build first" }
        & $profdata.FullName merge -o (Join-Path $pgo 'merged.profdata') $raws.FullName
        if ($LASTEXITCODE) { throw 'llvm-profdata merge failed' }
        $flags += " -Cprofile-use=$(Join-Path $pgo 'merged.profdata') -Cllvm-args=-pgo-warn-missing-function"
        $target = Join-Path $src 'target-pgo-use'
    }
}
$env:RUSTFLAGS = $flags
$env:CARGO_TARGET_DIR = $target
Set-Location $src
$sw = [Diagnostics.Stopwatch]::StartNew()
$ErrorActionPreference = 'Continue'
cargo build --release --locked -p larp 2>&1 | ForEach-Object { "$_" }
$code = $LASTEXITCODE
$ErrorActionPreference = 'Stop'
if ($code) { throw "cargo build failed ($code)" }
Write-Host "built ($Mode) in $([int]$sw.Elapsed.TotalMinutes) min: $(Join-Path $target 'release\vodka.exe')"
