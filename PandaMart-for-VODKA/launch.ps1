# Starts the game with PandaMart, through the vodka.exe in bin\ (VODKA v0.7.0 with PandaMart built in), as an Xbox Series X.
# Everything it needs is in this folder, except your own copy of the game (game_dir in options.ini).
# Your saves and the shader cache are VODKA's own folders: %LOCALAPPDATA%\larp\data and \cache,
# unless options.ini names others (data_dir, cache_dir). DLSS is used only if dlss_dir names your own copy.
# -PlainList: no PandaMart on the phone; Y in the phone's My Vehicles app opens a plain list instead.
# -Intro: play the intro instead of skipping to the menu.
# -InputScript <file>: a scripted pad (for testing only).
# -TestEnv "LARP_NAME=value;...": more switches for this start (for testing only).
param([switch]$Intro, [switch]$PlainList, [string]$InputScript = '', [string]$TestEnv = '')
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$ini = Join-Path $here 'options.ini'

# --- options.ini (Read-Options and Get-OwnedAddons come from larp's own bin\options.ps1, with the keys
# --- data_dir, cache_dir and dlss_dir added and the folder checks below) ---
$OptionDefaults = [ordered]@{ game_dir = ''; data_dir = ''; cache_dir = ''; dlss_dir = ''; frame_rate = '60'; resolution = 'default'; stream_budget = 'default'; licenses = 'none' }
$Folders = 'game_dir', 'data_dir', 'cache_dir', 'dlss_dir'
$Resolutions = '3840x2160', '2560x1440', '1920x1080', '1664x936', '1280x720'
$Addons = [ordered]@{
    ultimate = @{ id = '9PN4LLBR8RCH'; what = 'the Ultimate Edition Upgrade' }
    vcp      = @{ id = '9PLVSSH8849X'; what = 'the Vice City Pack' }
}

function Get-OwnedAddons([string]$Value, [string]$Ini) {
    $names = @(switch ($Value) {
            'none' { }
            'all' { $Addons.Keys }
            default { $_ -split ',' | ForEach-Object { $_.Trim() } }
        })
    foreach ($n in $names) {
        if (-not $Addons.Contains($n)) {
            throw "${Ini}: licenses is none, all, or names of $($Addons.Keys -join ', ') separated by commas, not $Value"
        }
    }
    @($names | Select-Object -Unique)
}

function Read-Options([string]$Ini) {
    $opt = @{}
    foreach ($k in $OptionDefaults.Keys) { $opt[$k] = $OptionDefaults[$k] }
    if (-not (Test-Path -LiteralPath $Ini)) { throw "There is no options.ini beside launch.ps1 ($Ini)." }
    foreach ($line in Get-Content -LiteralPath $Ini -Encoding UTF8) {
        $t = $line.Trim()
        if (-not $t -or $t -match '^[;#]') { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim() }
        $k = $k.ToLowerInvariant()
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${Ini}: not an option: $line" }
        # A folder is the rest of its line as written (it may hold a ; or a #); any other value ends
        # where a comment starts.
        if ($k -in $Folders) { $v = $v.Trim('"') } else { $v = ($v -replace '[;#].*$', '').Trim().ToLowerInvariant() }
        $opt[$k] = $v
    }
    if ($opt['frame_rate'] -notin '30', '40', '60') {
        throw "${Ini}: frame_rate is 30, 40 or 60, not $($opt['frame_rate'])"
    }
    if ($opt['resolution'] -ne 'default' -and $opt['resolution'] -notin $Resolutions) {
        throw "${Ini}: resolution is default or one of $($Resolutions -join ', '), not $($opt['resolution'])"
    }
    if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
        throw "${Ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
    }
    $null = Get-OwnedAddons $opt['licenses'] $Ini
    $opt
}

function Stop-Plain([string]$Text) {
    Write-Host ''
    Write-Host $Text -ForegroundColor Yellow
    Write-Host "Open options.ini in this folder, fix that line, save it and start again."
    exit 1
}

try { $opt = Read-Options $ini } catch { Stop-Plain $_.Exception.Message }

# The game's folder: required, and it must hold the game.
$game = $opt['game_dir']
if (-not $game -or $game -like '<*') { Stop-Plain "game_dir is not set: write the folder of your copy of the game after game_dir =" }
$title = Join-Path $game 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $title)) { Stop-Plain "game_dir is $game, but there is no game_scarlett_master.exe in it." }
$gameFull = (Resolve-Path -LiteralPath $game).Path.TrimEnd('\') + '\'

# Saves and cache: VODKA's own folders unless set. VODKA will not write inside the game's folder.
foreach ($k in 'data_dir', 'cache_dir') {
    $v = $opt[$k]
    if (-not $v -or $v -like '<*') { $opt[$k] = ''; continue }
    if (-not (Test-Path -LiteralPath $v)) { Stop-Plain "$k is $v, but that folder does not exist. Make it, or leave $k empty for VODKA's own folder." }
    $full = (Resolve-Path -LiteralPath $v).Path.TrimEnd('\') + '\'
    if ($full.StartsWith($gameFull, [System.StringComparison]::OrdinalIgnoreCase)) { Stop-Plain "$k is inside the game's folder. Pick a folder outside it." }
}

# DLSS: only your own copy, only if dlss_dir names it.
$dlss = $opt['dlss_dir']
if ($dlss -and $dlss -notlike '<*') {
    if (-not (Test-Path -LiteralPath (Join-Path $dlss 'nvngx_dlss.dll'))) { Stop-Plain "dlss_dir is $dlss, but there is no nvngx_dlss.dll in it. Leave dlss_dir empty to play without DLSS." }
} else { $dlss = '' }

if (Get-Process vodka -ErrorAction SilentlyContinue) { Stop-Plain 'vodka.exe is already running: close it first.' }

Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
if ($opt['data_dir']) { $env:LARP_DATA_DIR = $opt['data_dir'] }
if ($opt['cache_dir']) { $env:LARP_CACHE_DIR = $opt['cache_dir'] }
if ($dlss) { $env:LARP_DLSS_PATH = $dlss }
$env:LARP_FRAME_RATE = $opt['frame_rate']
if ($opt['resolution'] -ne 'default') { $env:LARP_RESOLUTION = $opt['resolution'] }
$owned = @(Get-OwnedAddons $opt['licenses'] $ini)
if ($owned.Count) { $env:LARP_OWNED = ($owned | ForEach-Object { $Addons[$_].id }) -join ',' }
$bindings = Join-Path $here 'bindings.ini'
if (Test-Path -LiteralPath $bindings) { $env:LARP_MNK_BINDINGS = $bindings }
if ($InputScript) { $env:LARP_INPUT_SCRIPT = $InputScript }
# The mod: PandaMart on the phone, its numbers in pandamart.ini here (PandaMart's own numbers without it).
$env:LARP_SHOP = '1'
if ($PlainList) { $env:LARP_SHOP_PHONE = '0' }
$env:LARP_PANDAMART_INI = Join-Path $here 'pandamart.ini'
foreach ($pair in @($TestEnv -split ';' | Where-Object { $_.Trim() })) {
    $k, $v = $pair -split '=', 2
    if ($k.Trim() -notmatch '^LARP_[A-Z0-9_]+$' -or $null -eq $v) { Stop-Plain "-TestEnv: not a LARP_NAME=value pair: $pair" }
    Set-Item -Path "env:$($k.Trim())" -Value $v
}

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $logs | Out-Null
$log = Join-Path $logs 'play.log'
Set-Location $here
$args_ = @('run', "`"$title`"", '--execute')
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }
Write-Host "game: $title, as an Xbox Series X, with PandaMart"
Write-Host "saves: $(if ($opt['data_dir']) { $opt['data_dir'] } else { "VODKA's own folder (%LOCALAPPDATA%\larp\data)" })"
Write-Host "log:   $log"
$p = Start-Process -FilePath (Join-Path $here 'bin\vodka.exe') -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.Id | Set-Content (Join-Path $logs 'game.pid')
$p.WaitForExit()
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
