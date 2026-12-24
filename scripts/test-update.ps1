# Installs the last published release, gives it a player's files, updates it with -NewSetup and
# checks that every one of those files is still there, byte for byte. For throwaway CI machines only.
param([Parameter(Mandatory)][string]$NewSetup)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'This replaces the installed launcher; run it only on a CI machine.' }

$app = "$env:ProgramFiles\Lapis Launcher"
$data = "$env:LOCALAPPDATA\dev.lapis.launcher-gpui"
$games = 'C:\Games'
$quiet = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/ALLUSERS'

function Invoke-Program([string]$Path, [string[]]$Arguments, [string]$Output) {
    $options = @{ FilePath = $Path; ArgumentList = $Arguments; PassThru = $true }
    if ($Output) { $options.RedirectStandardOutput = $Output }
    $process = Start-Process @options
    if (-not $process.WaitForExit(180000)) { $process.Kill(); throw "$Path $Arguments did not finish" }
    if ($process.ExitCode -ne 0) { throw "$Path $Arguments ended with $($process.ExitCode)" }
}
function Get-Prints([string[]]$Folders) {
    $prints = @{}
    Get-ChildItem $Folders -Recurse -File -Force | ForEach-Object {
        $prints[$_.FullName] = (Get-FileHash $_.FullName).Hash
    }
    $prints
}
function Assert-Kept($Before, [string]$When) {
    $lost = $Before.Keys | Where-Object {
        -not (Test-Path -LiteralPath $_) -or (Get-FileHash -LiteralPath $_).Hash -ne $Before[$_]
    }
    if ($lost) { throw "$When changed or removed:`n$($lost -join "`n")" }
    "$When kept all $($Before.Count) files"
}

# 1. The last release, as players have it.
$last = gh release list --limit 20 --json tagName --jq '.[].tagName' |
    Where-Object { $_ -like 'gpui-v*' -and $_ -ne $env:GITHUB_REF_NAME } | Select-Object -First 1
New-Item -ItemType Directory -Force old | Out-Null
gh release download $last --pattern '*-setup.exe' --dir old --clobber
$oldSetup = (Get-ChildItem old\*-setup.exe | Select-Object -First 1).FullName
"Updating from $last"
Invoke-Program $oldSetup $quiet
# It makes its own database and installs the bundled extensions.
Invoke-Program "$app\lapis-launcher.exe" @('--export-library', "$PWD\before.json")

# 2. A player's files: settings, an extension and saves of their own, a game, a portable library,
# and a game put inside the program folder.
$files = @{
    "$data\ui-prefs.json"                          = '{"update_channel":"pre-release","library_sort":"rating","pinned_games":["a"],"someday":7}'
    "$data\extensions\my-own\extension.json"       = '{"mine":true}'
    "$data\extension-data\my-own\config.json"      = '{"token":"kept"}'
    "$data\emulator-saves\480\save.dat"            = 'progress'
    "$games\Example\game.exe"                      = 'not a real game'
    "$games\Example\config\settings.ini"           = 'fullscreen=1'
    "$app\lapis-data\records.db"                   = 'a portable library'
    "$app\My Game\game.dat"                        = 'inside the program folder'
}
foreach ($file in $files.GetEnumerator()) {
    New-Item -ItemType Directory -Force (Split-Path $file.Key) | Out-Null
    [IO.File]::WriteAllText($file.Key, $file.Value)
}
$before = Get-Prints $data, $games, "$app\lapis-data", "$app\My Game"
$oldExe = (Get-FileHash "$app\lapis-launcher.exe").Hash

# 3. The update.
Invoke-Program $NewSetup $quiet
Assert-Kept $before 'The update'
if ((Get-FileHash "$app\lapis-launcher.exe").Hash -eq $oldExe) { throw 'The program was not replaced' }
if (-not (Test-Path "$app\lapis-rune-hud.exe")) { throw 'The HUD was not installed' }

# 4. The new version opens the same library and keeps settings it does not know.
Invoke-Program "$app\lapis-launcher.exe" @('--export-library', "$PWD\after.json")
if ((Get-Content before.json -Raw).Trim() -ne (Get-Content after.json -Raw).Trim()) {
    throw 'The library reads differently after the update'
}
$prefs = Get-Content "$data\ui-prefs.json" -Raw | ConvertFrom-Json
if ($prefs.someday -ne 7 -or $prefs.library_sort -ne 'rating') { throw 'Settings were lost' }
$mine = @{}
$files.Keys | Where-Object { $_ -notlike '*ui-prefs.json' } | ForEach-Object { $mine[$_] = $before[$_] }
Assert-Kept $mine 'The first start'

# 5. Uninstalling removes the program and nothing else.
Invoke-Program "$app\unins000.exe" @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
Assert-Kept $mine 'Uninstalling'
