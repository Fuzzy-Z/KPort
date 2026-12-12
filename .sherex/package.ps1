# Sherex AMD: builds a release's package from a built tree.
#
#   .sherex\package.ps1 -Version 1.3.28 -VodkaBase 0.5.2 -Runtimes <folder> -Out <folder>
#
# -Runtimes: a folder holding the files that do not come from this repository: D3D12\ (Agility SDK
# 1.621.0), fsr\ (FidelityFX SDK 2.4.0) and licencas\ (the previous release's package works).
# Needs target\release\vodka.exe, target\shader-replace-amd-wide\ and
# launcher\src-tauri\target\release\sherex-launcher.exe (the release builds).
#
# Out: Sherex-AMD-<v>\ (the package, with sherex-files.txt), Sherex-AMD-<v>-win64.zip (that folder),
# Sherex-AMD-<v>-update.zip (its files, to extract into an install) and SHA256SUMS.txt (both zips).
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$VodkaBase,
    [Parameter(Mandatory = $true)][string]$Runtimes,
    [Parameter(Mandatory = $true)][string]$Out,
    # Sherex AMD: 'rdna' packages Sherex RDNA (Sherex-RDNA-<v>, the launcher built with
    # SHEREX_EDITION=rdna), for older AMD cards; same folders and files as Sherex AMD.
    [ValidateSet('amd', 'rdna')][string]$Edition = 'amd'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ($Version -notmatch '^\d+\.\d+\.28$') { throw "A versao do Sherex tem que terminar em .28 (pedida: '$Version')." }
$VodkaBase = $VodkaBase.TrimStart('v')
$utf8 = [Text.UTF8Encoding]::new($false)

$product = if ($Edition -eq 'rdna') { 'Sherex RDNA' } else { 'Sherex AMD' }
$name = if ($Edition -eq 'rdna') { "Sherex-RDNA-$Version" } else { "Sherex-AMD-$Version" }
New-Item -ItemType Directory -Force $Out | Out-Null
$pkg = Join-Path $Out $name
if (Test-Path $pkg) { throw "$pkg ja existe: use uma pasta de saida vazia." }
New-Item -ItemType Directory $pkg | Out-Null

# The program, from this tree's builds.
$vodka = Join-Path $root 'target\release\vodka.exe'
$launcher = Join-Path $root 'launcher\src-tauri\target\release\sherex-launcher.exe'
$shaders = Join-Path $root 'target\shader-replace-amd-wide'
foreach ($need in $vodka, $launcher, $shaders) { if (-not (Test-Path $need)) { throw "Falta $need (compile antes)." } }
Copy-Item $vodka, $launcher $pkg
New-Item -ItemType Directory (Join-Path $pkg 'shader-replace-amd-wide') | Out-Null
Copy-Item (Join-Path $shaders '*') (Join-Path $pkg 'shader-replace-amd-wide') -Recurse

# Every AMD replacement shader the sources list must be there (shaders\replace-amd).
$expected = Get-ChildItem (Join-Path $root 'shaders\replace-amd') -File | ForEach-Object {
    $source = $_
    switch ($source.Extension.ToLower()) {
        '.hlsl' { [IO.Path]::ChangeExtension($source.Name, 'dxil').ToLower() }
        '.views' { $source.Name.ToLower() }
        '.interface' { $source.Name.ToLower() }
    }
} | Sort-Object -Unique
$built = Get-ChildItem (Join-Path $pkg 'shader-replace-amd-wide') -File | ForEach-Object { $_.Name.ToLower() }
$missing = $expected | Where-Object { $built -notcontains $_ }
if ($missing) { throw "Shaders AMD faltando no build: $($missing -join ', ')" }

# The runtimes and licences (not in this repository).
foreach ($dir in 'D3D12', 'fsr', 'licencas') {
    $from = Join-Path $Runtimes $dir
    if (-not (Test-Path $from)) { throw "Falta $from." }
    New-Item -ItemType Directory (Join-Path $pkg $dir) | Out-Null
    Copy-Item (Join-Path $from '*') (Join-Path $pkg $dir) -Recurse
}
# Sherex AMD 1.16.28: the Kerosene mod menu (MIT), which the launcher's "Kerosene" option puts beside
# vodka.exe (launcher process.rs sync_kerosene); its licences go with the others.
$kerosene = Get-ChildItem (Join-Path $root 'third-party') -Directory -Filter 'kerosene-*' | Sort-Object Name | Select-Object -Last 1
if (-not $kerosene) { throw 'Falta third-party\kerosene-*.' }
New-Item -ItemType Directory (Join-Path $pkg 'kerosene') | Out-Null
foreach ($part in 'bin', 'mods') { Copy-Item (Join-Path $kerosene.FullName $part) (Join-Path $pkg 'kerosene') -Recurse }
Get-ChildItem (Join-Path $kerosene.FullName 'licenses') -File | ForEach-Object {
    $licence = if ($_.Name -like 'Kerosene-*') { $_.Name } else { "Kerosene-" + $_.Name }
    Copy-Item $_.FullName (Join-Path $pkg ("licencas\" + $licence))
}
# VODKA's licence carries the base it is: one, for this one.
Get-ChildItem (Join-Path $pkg 'licencas') -Filter 'VODKA-*-GPL-3.0-LICENSE.txt' | Remove-Item -Force
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $pkg "licencas\VODKA-$VodkaBase-GPL-3.0-LICENSE.txt")

# The texts, from the templates.
foreach ($file in 'LEIA-ME.txt', 'JOGAR-sem-launcher.cmd') {
    $text = [IO.File]::ReadAllText((Join-Path $PSScriptRoot "package\$file")).Replace('{VERSION}', $Version).Replace('{VODKA}', $VodkaBase).Replace('Sherex AMD', $product)
    # The crash diagnosis the .cmd runs (package\diagnostico.ps1), inside it: one file to hand to a player.
    $diag = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'package\diagnostico.ps1'))
    $text = $text.Replace('{DIAG}', [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($diag)))
    # CRLF: cmd.exe misreads a batch file with bare LF line ends (it closed at once for players).
    $text = ($text -replace "`r`n", "`n") -replace "`n", "`r`n"
    [IO.File]::WriteAllText((Join-Path $pkg $file), $text, $utf8)
}

# The list of the package's own files (the launcher removes an older version's leftovers by it).
$files = Get-ChildItem $pkg -Recurse -File | ForEach-Object { $_.FullName.Substring($pkg.Length + 1).Replace('\', '/') } | Sort-Object
$manifest = @("# $product ${Version}: os arquivos deste pacote (o launcher apaga das pastas do pacote o que nao estiver aqui).", 'sherex-files.txt') + $files
[IO.File]::WriteAllText((Join-Path $pkg 'sherex-files.txt'), ($manifest -join "`r`n") + "`r`n", $utf8)

# No folder may sit inside one of the same name (a copy over an existing one).
foreach ($dir in Get-ChildItem $pkg -Directory) {
    if (Test-Path (Join-Path $dir.FullName $dir.Name)) { throw "Pasta duplicada: $($dir.FullName)\$($dir.Name)" }
}

$full = Join-Path $Out "$name-win64.zip"
$update = Join-Path $Out "$name-update.zip"
Compress-Archive -Path $pkg -DestinationPath $full -CompressionLevel Optimal
Compress-Archive -Path (Join-Path $pkg '*') -DestinationPath $update -CompressionLevel Optimal
$sums = foreach ($zip in $full, $update) { '{0}  {1}' -f (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower(), (Split-Path $zip -Leaf) }
[IO.File]::WriteAllText((Join-Path $Out 'SHA256SUMS.txt'), ($sums -join "`n") + "`n", $utf8)

"Pacote: $pkg ($($files.Count + 1) arquivos)"
$sums
