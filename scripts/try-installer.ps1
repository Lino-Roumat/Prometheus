# Installs the new build the way a person would, over the version that is published now. Checks that its
# window really comes up and that data is kept and written, then removes it. Runs on a throwaway Windows machine.
$ErrorActionPreference = 'Stop'

$app = "$env:LOCALAPPDATA\Prometheus\prometheus.exe"
$ready = Join-Path $env:RUNNER_TEMP 'ready.txt'
$env:PROMETHEUS_READY_FILE = $ready
# lets the tests below look inside the window
$env:PROMETHEUS_CHECK_PORT = '9222'
# an installer opens the app through the desktop of Windows, which only knows what is set for the whole account
foreach ($name in 'PROMETHEUS_READY_FILE', 'PROMETHEUS_CHECK_PORT') {
  [Environment]::SetEnvironmentVariable($name, (Get-Item "Env:$name").Value, 'User')
}

function Install($setup, $arguments = '/S') {
  Start-Process $setup.FullName $arguments -Wait
  if (-not (Test-Path $app)) { throw "Not installed at $app" }
}
# the window stays hidden until there is something to see, and a hidden one can't be closed
function Wait-Screen($run) {
  $until = (Get-Date).AddSeconds(90)
  while (-not (Test-Path $ready)) {
    if ($run.HasExited) { throw "The app closed by itself, code $($run.ExitCode)" }
    if ((Get-Date) -gt $until) { throw 'The screen did not come up' }
    Start-Sleep -Milliseconds 300
  }
  Start-Sleep 3
}
function Open-App {
  Remove-Item $ready -ErrorAction SilentlyContinue
  $run = Start-Process $app -PassThru
  Wait-Screen $run
  $run
}
# The app closed or was replaced, and the installer opens it again. Nobody clicks anything meanwhile.
function Wait-Again($what) {
  $until = (Get-Date).AddSeconds(120)
  while (-not (Test-Path $ready)) {
    if ((Get-Date) -gt $until) {
      Get-Process | Where-Object MainWindowTitle | Format-Table Name, StartTime, ProductVersion, MainWindowTitle | Out-String | Write-Host
      throw "$what did not open the app again"
    }
    Start-Sleep -Milliseconds 300
  }
  $run = Get-Process prometheus | Select-Object -First 1
  Wait-Screen $run
  $run
}
function Close-App($run) {
  $run.Refresh()
  if (-not $run.CloseMainWindow()) { throw 'The app has no window to close' }
  if (-not $run.WaitForExit(15000)) { throw 'The app did not close' }
}

$setup = Get-ChildItem target/release/bundle/nsis/*-setup.exe | Select-Object -First 1
# Keep the release disclosure accurate. Update it when signing is provisioned.
$signature = Get-AuthenticodeSignature -LiteralPath $setup.FullName
if ($signature.Status -ne 'NotSigned') { throw "Expected an unsigned installer for this build, got $($signature.Status)" }
Write-Host 'Windows reports an unsigned installer. Publisher identity is unavailable.'
$version = (Get-Content package.json -Raw | ConvertFrom-Json).version

# the version people have now comes first, so that this one is tried as an update
$tags = gh api "repos/$env:GITHUB_REPOSITORY/releases?per_page=100" --jq '.[] | select(.draft or .prerelease | not) | .tag_name'
if ($LASTEXITCODE -ne 0) { throw 'The published versions could not be listed' }
$before = $tags | Where-Object { $_ -ne "v$version" } | Select-Object -First 1
if ($before) {
  $old = Join-Path $env:RUNNER_TEMP 'before'
  gh release download $before --repo $env:GITHUB_REPOSITORY --pattern '*-setup.exe' --dir $old
  if ($LASTEXITCODE -ne 0) { throw "$before could not be downloaded" }
  Install (Get-ChildItem "$old\*-setup.exe" | Select-Object -First 1)
  $run = Open-App
  node screens/installed-update.ts write
  if ($LASTEXITCODE -ne 0) { throw "Nothing could be saved in $before" }
  Close-App $run
}

if ($before) {
  # opened by hand over an older version, it asks nothing and suggests no uninstalling. Prometheus before 1.12.0
  # starts it nearly the same way.
  Remove-Item $ready
  Start-Process $setup.FullName
  $run = Wait-Again 'The installer'
} else {
  Install $setup
  $run = Open-App
}
$installed = (Get-Item $app).VersionInfo.ProductVersion
if ($installed -notlike "$version*") { throw "$installed is installed, not $version" }
if ($before) {
  node screens/installed-update.ts read
  if ($LASTEXITCODE -ne 0) { throw "What was saved in $before is gone" }
  Write-Host "Updated from $before, and what was saved is still there."
  node screens/installed-tour.ts
  if ($LASTEXITCODE -ne 0) { throw 'The tour of this version did not begin by itself' }
}

# An update the way the app does it: first at a start, then with the button, then asked for the way a phone does. There is nothing newer than this
# version yet, so the app is told to take the same one again.
$env:PROMETHEUS_CHECK_UPDATE = '1'
function Offer {
  $at = "$env:LOCALAPPDATA\app.prometheus.desktop\updates\ready"
  New-Item $at -ItemType Directory -Force | Out-Null
  Copy-Item $setup.FullName "$at\Prometheus-setup.exe"
  $digest = (Get-FileHash $setup.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
  @{ version = $version; size = $setup.Length; commit = 'a' * 40; digest = $digest } | ConvertTo-Json | Set-Content "$at\release.json" -Encoding ascii
}
# The ones made before an update, with their time. Those of a day have none, and a new day may begin meanwhile.
function Copies { @(Get-ChildItem "$env:APPDATA\app.prometheus.desktop\copies\*-*T*.db").Count }
# What the app left behind says why an update stayed out: core/src/update/shelf.rs.
function Kept {
  $shelf = "$env:LOCALAPPDATA\app.prometheus.desktop\updates"
  $names = 'ready\release.json', 'ready\Prometheus-setup.exe', 'ready\unchecked.json', 'tried.json' | Where-Object { Test-Path "$shelf\$_" }
  if ($names) { $names -join ', ' } else { 'nothing' }
}
# Opens the app with an update that is ready. Yes when it closed for that, no when it opened without it.
function Start-Update {
  Remove-Item $ready -ErrorAction SilentlyContinue
  $script:run = Start-Process $app -PassThru
  $until = (Get-Date).AddSeconds(60)
  while (-not $run.HasExited) {
    if (Test-Path $ready) { return $false }
    if ((Get-Date) -gt $until) { throw "The app neither opened nor made room for its update. In its folder: $(Kept)" }
    Start-Sleep -Milliseconds 200
  }
  $true
}
$copies = Copies
Close-App $run
Offer
if ($env:GITHUB_ACTIONS -eq 'true') {
  # Windows gives no answer about the publisher: the app opens as it is, and keeps the update for the next start.
  # Only on a throwaway machine, since every other Windows PowerShell waits meanwhile too.
  $slow = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\powershell.exe'
  New-Item $slow -Force | Out-Null
  Set-ItemProperty $slow Debugger "$env:SystemRoot\System32\cmd.exe /d /c ping -n 40 127.0.0.1 >nul & rem"
  try { $went = Start-Update } finally { Remove-Item $slow }
  if ($went) { throw 'The app closed for an update that Windows gave no answer about' }
  if ((Kept) -ne 'ready\release.json, ready\Prometheus-setup.exe, ready\unchecked.json') { throw "The update was not kept for the next start. In its folder: $(Kept)" }
  if ((Copies) -ne $copies) { throw 'A copy was made for an update that did not go in' }
  Write-Host 'Without an answer from Windows the update waited for the next start.'
  Start-Sleep 3
  Close-App $run
}
# a slow machine may really give no answer in time, and then the next start has to do it
foreach ($n in 1..2) {
  $went = Start-Update
  if ($went -or (Kept) -notlike '*unchecked.json*') { break }
  Write-Host 'Windows was too slow to check the publisher, so the next start tries again.'
  Start-Sleep 3
  Close-App $run
}
if (-not $went) { throw "The app did not make room for its update. In its folder: $(Kept)" }
$run = Wait-Again 'The update at a start'
node screens/installed-restart.ts went
if ($LASTEXITCODE -ne 0) { throw 'The app does not say that it was updated' }
if ((Copies) -ne $copies + 1) { throw 'No copy was made before the update' }

foreach ($how in 'press', 'ask') {
  Close-App $run
  Offer
  $run = Open-App
  Remove-Item $ready
  node screens/installed-restart.ts $how
  if ($LASTEXITCODE -ne 0) { throw "The update could not be started: $how" }
  if (-not $run.WaitForExit(60000)) { throw "The app did not close for its update: $how. In its folder: $(Kept)" }
  $run = Wait-Again "The update ($how)"
  node screens/installed-restart.ts went back
  if ($LASTEXITCODE -ne 0) { throw "The app did not come back the way it was: $how" }
}
Remove-Item Env:PROMETHEUS_CHECK_UPDATE
if ($before) {
  node screens/installed-update.ts read
  if ($LASTEXITCODE -ne 0) { throw "What was saved in $before is gone" }
  if ($env:GITHUB_ACTIONS -eq 'true') {
    # Give the disposable runner an empty profile containing only the tested manual backup.
    node screens/installed-update.ts backup
    if ($LASTEXITCODE -ne 0) { throw 'The installed app could not test a manual backup' }
    Close-App $run
    $data = "$env:APPDATA\app.prometheus.desktop"
    $prior = Join-Path $env:RUNNER_TEMP 'profile-before-recovery'
    Move-Item -LiteralPath $data -Destination $prior
    New-Item "$data\copies" -ItemType Directory -Force | Out-Null
    $manual = @(Get-ChildItem "$prior\copies\*-manual.db")
    if ($manual.Count -ne 1) { throw 'Expected one manual copy' }
    Copy-Item -LiteralPath $manual[0].FullName -Destination "$data\copies"
    $run = Open-App
    node screens/installed-update.ts recovered
    if ($LASTEXITCODE -ne 0) { throw 'The clean profile lost the project or did not use the manual backup' }
    Write-Host 'Recovered the project in a clean Windows profile from a tested manual backup.'
  }
}
Write-Host 'Updated itself at a start, with the button and the way a phone asks for it.'

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$size = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$image = New-Object System.Drawing.Bitmap $size.Width, $size.Height
[System.Drawing.Graphics]::FromImage($image).CopyFromScreen(0, 0, 0, 0, $image.Size)
$image.Save((Join-Path $PWD 'installed.png'))

node screens/installed-seal.ts
if ($LASTEXITCODE -eq 1) { throw 'A web page got out of the sealed preview' }
if ($LASTEXITCODE -ne 0) { throw 'The sealed preview could not be checked' }

node screens/installed-fence.ts
if ($LASTEXITCODE -ne 0) { throw 'Running programs could not be turned on' }
if (@(Get-LocalUser Prometheus*).Count -ne 2) { throw 'The accounts of the fence are missing' }

Close-App $run
node screens/installed-play.ts prepare
if ($LASTEXITCODE -ne 0) { throw 'Nothing to play could be prepared' }
$run = Open-App
node screens/installed-play.ts
if ($LASTEXITCODE -ne 0) { throw 'What the agent made could not be played the way it should' }
node screens/installed-tryout.ts
if ($LASTEXITCODE -ne 0) { throw 'The agent could not try out a page the way it should' }

if (-not (Test-Path "$env:APPDATA\app.prometheus.desktop\prometheus.db")) { throw 'No data was saved' }
if (-not (Get-ChildItem "$env:APPDATA\app.prometheus.desktop\copies\*.db")) { throw 'No daily copy was made' }

Close-App $run

# the person goes back to an earlier backup and returns, without opening a folder
$run = Open-App
node screens/installed-back.ts
if ($LASTEXITCODE -ne 0) { throw 'The app could not go back to an earlier backup and return' }
$run = Get-Process prometheus | Select-Object -First 1
Wait-Screen $run
Close-App $run

# damaged data that no copy can replace: the app says so, starts fresh when asked, and throws nothing away
$data = "$env:APPDATA\app.prometheus.desktop"
Remove-Item "$data\prometheus.db-*"
Get-ChildItem "$data\prometheus.db", "$data\copies\*.db" | ForEach-Object { Set-Content $_.FullName 'not a database' }
$run = Open-App
Remove-Item $ready
node screens/installed-damaged.ts
if ($LASTEXITCODE -ne 0) { throw 'Prometheus could not start fresh after its data was damaged' }
if (-not $run.WaitForExit(15000)) { throw 'The app that could not open the data is still running' }
if (-not (Select-String -Quiet 'not a database' "$data\kept-*\prometheus.db")) { throw 'The damaged data was not kept' }
$run = Get-Process prometheus | Select-Object -First 1
Wait-Screen $run
Close-App $run

Start-Process "$env:LOCALAPPDATA\Prometheus\uninstall.exe" '/S' -Wait
Start-Sleep 5
if (Test-Path $app) { throw 'It was not removed' }
if (Get-LocalUser Prometheus* -ErrorAction SilentlyContinue) { throw 'The accounts of the fence were left behind' }
if (Get-LocalGroup Prometheus* -ErrorAction SilentlyContinue) { throw 'The group of the fence was left behind' }
if (Test-Path "$env:ProgramData\Prometheus\fence") { throw 'The folder of the fence was left behind' }
if (-not (Test-Path "$env:APPDATA\app.prometheus.desktop\prometheus.db")) { throw 'Removing the app must not remove the chats' }
Write-Host 'Installed, opened, closed and removed.'
