# tour.ps1: the screenshot tour on Windows (S2-C1; core testing/05-evidence.md section 2), the twin of tour.sh.
#
# Installs the installer packaging/harness/windows/package.ps1 produced, silently, into a tour folder; starts the
# scripted instance (built from a core checkout at the rev extensions/harness/Cargo.toml pins; it lists a plugin that
# owns the governance hooks and answers with the verdicts of instance/verdicts.json); signs in with
# "harness login --stdin"; seeds sessions with "harness run" (seeds.txt; a seed that reverts drives the run's control
# stream); then for each state in states.txt reachable by launch or deep link: brings the window to it, waits,
# captures the window (user32 + System.Drawing) and checks the capture is not blank and matches the window's size.
# States that need the instance out of reach are captured last, after it is stopped; then the instance is restarted on
# the same port serving a manifest whose signature fails to a freshly signed-in data root, and once more accepting another personal
# access token, so the app refuses the stored credential and signs out. Every start of the instance seeds its Drive
# store with the documents in drive\. States no link reaches go to the manual-walk list with the reason states.txt gives. The user's data root is moved aside for the tour and put back
# after. Same outputs as tour.sh.
#
# Usage:
#   powershell -NoProfile -File extensions\harness\tests\tour\tour.ps1 -Out DIR [-Core DIR] [-Installer PATH]
#        [-Settle SECONDS] [-DryRun]
param(
    [Parameter(Mandatory = $true)][string]$Out,
    [string]$Core = "",
    [string]$Installer = "",
    [int]$Settle = 4,
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version 3

$here = $PSScriptRoot
$root = (Resolve-Path (Join-Path $here "..\..\..\..")).Path
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

$scheme = "sp-harness"
$displayName = "systemprompt Harness"
$governancePlugin = "tour-governance"
$localData = [Environment]::GetFolderPath("LocalApplicationData")
if (-not $localData) { $localData = Join-Path $HOME "AppData\Local" }
$dataRoot = Join-Path $localData "systemprompt\$displayName"
$cargoToml = Get-Content (Join-Path $root "extensions\harness\Cargo.toml")
$pinnedRev = ($cargoToml | Select-String '^systemprompt-harness = .*rev = "([0-9a-f]+)"').Matches[0].Groups[1].Value
$results = Join-Path $Out "tour.tsv"
$manual = Join-Path $Out "manual-walk.txt"
Set-Content -Path $results -Value "number|slug|theme|status|file|note" -Encoding utf8
Set-Content -Path $manual -Value $null -Encoding utf8
$script:failures = 0
$script:sessions = @{}
$script:signedIn = $false
$script:blocked = ""
$script:proc = $null
$installDir = Join-Path $localData "sp-harness-tour"
$binary = Join-Path $installDir "harness.exe"
$project = Join-Path $Out ".workspace"
$backup = ""
$instance = $null
$script:instanceExe = ""
$script:instancePort = 0
$script:baseUrl = ""
$script:pat = ""
# Why: bad-signature, because no stale version can be refused here: the restart generates new keys, so the data
# root signed in before cannot keep its pin and is replaced, and a fresh one accepts any first version. The sign-in
# itself fetches the first manifest to summarise it, so stale-version serves the older version from the app's
# first poll on, with nothing applied to compare it with, and the same version every poll after. A signature
# that does not verify is refused on every poll, the first included, and shows the rejected-manifest banner.
$manifestFault = "bad-signature"
$refusedPat = "sp-live-tour-refused-credential"
$documents = @(Get-ChildItem -File (Join-Path $here "drive") | ForEach-Object { "--document"; "tour/$($_.Name)=$($_.FullName)" })

function Write-Record($number, $slug, $theme, $status, $file, $note) {
    Add-Content -Path $results -Value ("{0}|{1}|{2}|{3}|{4}|{5}" -f $number, $slug, $theme, $status, $file, $note) -Encoding utf8
    if ($status -eq "failed" -or $status -eq "blocked") { $script:failures++ }
    $suffix = ""
    if ($note) { $suffix = " - $note" }
    Write-Host "  $number $slug ($theme): $status$suffix"
}

Add-Type -AssemblyName System.Drawing
if (-not $DryRun) {
    Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class TourWin {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int attribute, out RECT r, int size);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
    [TourWin]::SetProcessDPIAware() | Out-Null
}

# Returns "" when the capture passes, else why not.
function Test-Capture($file, $wantW, $wantH) {
    if (-not (Test-Path $file)) { return "no capture written" }
    $bitmap = [System.Drawing.Bitmap]::FromFile($file)
    try {
        if ($bitmap.Width -ne $wantW -or $bitmap.Height -ne $wantH) {
            return ("capture is {0}x{1}, the window {2}x{3}" -f $bitmap.Width, $bitmap.Height, $wantW, $wantH)
        }
        $first = $bitmap.GetPixel(0, 0).ToArgb()
        for ($y = 0; $y -lt $bitmap.Height; $y += [Math]::Max(1, [int]($bitmap.Height / 40))) {
            for ($x = 0; $x -lt $bitmap.Width; $x += [Math]::Max(1, [int]($bitmap.Width / 40))) {
                if ($bitmap.GetPixel($x, $y).ToArgb() -ne $first) { return "" }
            }
        }
        return "capture looks blank (every sampled pixel is one colour)"
    } finally { $bitmap.Dispose() }
}

function Save-Capture($number, $slug, $theme) {
    $file = Join-Path $Out "$number-$slug-$theme.png"
    if ($DryRun) {
        Copy-Item (Join-Path $here "fixture\screenshot.png") $file
        $probe = [System.Drawing.Image]::FromFile($file)
        $w = $probe.Width; $h = $probe.Height
        $probe.Dispose()
    } else {
        $script:proc.Refresh()
        $handle = $script:proc.MainWindowHandle
        if ($handle -eq [IntPtr]::Zero) { Write-Record $number $slug $theme "failed" "" "no window found"; return }
        [TourWin]::SetForegroundWindow($handle) | Out-Null
        Start-Sleep -Seconds 1
        $rect = New-Object TourWin+RECT
        # Why: GetWindowRect includes the invisible resize border, which shows the desktop behind the
        # window; attribute 9 is the frame as drawn.
        if ([TourWin]::DwmGetWindowAttribute($handle, 9, [ref]$rect, 16) -ne 0) {
            [TourWin]::GetWindowRect($handle, [ref]$rect) | Out-Null
        }
        $w = $rect.Right - $rect.Left; $h = $rect.Bottom - $rect.Top
        $bitmap = New-Object System.Drawing.Bitmap $w, $h
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bitmap.Size)
        $bitmap.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
        $graphics.Dispose(); $bitmap.Dispose()
    }
    $problem = Test-Capture $file $w $h
    if ($problem) { Write-Record $number $slug $theme "failed" (Split-Path $file -Leaf) $problem }
    else { Write-Record $number $slug $theme "captured" (Split-Path $file -Leaf) "" }
}

function Set-Theme($theme) {
    New-Item -ItemType Directory -Force (Join-Path $dataRoot "state") | Out-Null
    Set-Content -Path (Join-Path $dataRoot "state\ui-settings.json") -Value ('{"scheme":"' + $theme + '"}') -Encoding ascii
}

function Start-App {
    $script:proc = Start-Process -FilePath $binary -PassThru
    for ($i = 0; $i -lt 30; $i++) {
        Start-Sleep -Seconds 1
        $script:proc.Refresh()
        if ($script:proc.MainWindowHandle -ne [IntPtr]::Zero) { Start-Sleep -Seconds $Settle; return $true }
    }
    return $false
}

function Stop-App {
    Get-Process -Name harness -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $binary } | ForEach-Object {
        $_.CloseMainWindow() | Out-Null
        if (-not $_.WaitForExit(10000)) { $_.Kill() }
    }
}

function Open-Link($target) {
    if ($DryRun) { Write-Host "    would open $($scheme)://$target"; return }
    Start-Process "$($scheme)://$target"
    Start-Sleep -Seconds $Settle
}

function Expand-Target($target) {
    $target = $target.Replace("{project}", $project)
    foreach ($name in @($script:sessions.Keys)) { $target = $target.Replace("{session:$name}", $script:sessions[$name]) }
    return $target
}

function Format-Argument($value) { return '"' + ([string]$value).Replace('"', '\"') + '"' }

# Why: written as bytes, because the process's own input writer may open with a byte-order mark, which the first
# line of a control stream cannot carry. A run that already ended has nothing to read it.
function Send-Control($run, $text) {
    $bytes = [System.Text.Encoding]::ASCII.GetBytes($text + "`n")
    try {
        $run.StandardInput.BaseStream.Write($bytes, 0, $bytes.Length)
        $run.StandardInput.BaseStream.Flush()
    } catch [System.IO.IOException] {
        Write-Host "    the run had ended before: $text"
    }
}

# A run under --control, its control stream on standard input. Each permission request is approved once as it is
# asked; once every prompt has taken the session from busy to idle, the numbered prompt is reverted and the stream
# ended.
function Invoke-ControlSeed($name, $revert, $arguments, $prompts) {
    $log = Join-Path $Out "seed-$name.jsonl"
    if (-not (Select-String -Path $binary -Pattern "--control" -SimpleMatch -Quiet)) {
        Set-Content -Path $log -Value "this harness binary has no run --control (core command module older than the control stream)" -Encoding utf8
        return
    }
    $info = New-Object System.Diagnostics.ProcessStartInfo
    $info.FileName = $binary
    $info.Arguments = ((@($arguments) + "--control") | ForEach-Object { Format-Argument $_ }) -join " "
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.UseShellExecute = $false
    $run = [System.Diagnostics.Process]::Start($info)
    $lines = New-Object System.Collections.Generic.List[string]
    $turns = 0
    $busy = $false
    $sent = $false
    while ($null -ne ($line = $run.StandardOutput.ReadLine())) {
        $lines.Add($line)
        if ($line.StartsWith('{"type":"permission_asked"')) {
            $ask = ($line | ConvertFrom-Json).ask.id
            Send-Control $run ('{"do":"reply","id":"' + $ask + '","reply":{"type":"once"}}')
        } elseif ($line.StartsWith('{"type":"status"')) {
            $status = ($line | ConvertFrom-Json).status.type
            if ($status -eq "busy") { $busy = $true }
            elseif ($status -eq "idle") {
                if ($busy) { $turns++ }
                $busy = $false
            }
        }
        if (-not $sent -and $turns -ge $prompts) {
            Send-Control $run ('{"do":"revert","prompt":' + $revert + '}')
            Send-Control $run '{"do":"end"}'
            $sent = $true
        }
    }
    $run.WaitForExit()
    Set-Content -Path $log -Value $lines -Encoding utf8
}

# One line of seeds.txt.
function Invoke-Seed($name, $mode, $prompts) {
    $arguments = @("run", "--workspace", $project, "--timeout", "120")
    $list = @($prompts -split " ;; ")
    foreach ($prompt in $list) { $arguments += @("--prompt", $prompt) }
    if ($mode.StartsWith("revert:")) {
        Invoke-ControlSeed $name $mode.Substring(7) $arguments $list.Count
        return
    }
    $ErrorActionPreference = "Continue"
    # Why: the release binary is a window program; Windows PowerShell waits for one and reads its output
    # only when that output goes down a pipeline, not when it is redirected to a file.
    & $binary @arguments --permission-mode $mode 2>&1 | ForEach-Object { "$_" } | Set-Content -Encoding utf8 (Join-Path $Out "seed-$name.jsonl")
    $ErrorActionPreference = "Stop"
}

function Stop-Instance {
    if ($DryRun) { Write-Host "  would stop the scripted instance"; return }
    if ($script:instance) {
        $script:instance.Kill()
        $script:instance.WaitForExit()
        $script:instance = $null
    }
}

# The scripted instance with its fixed fixtures, the Drive documents and the arguments given, on the port the first
# start took. Sets the base URL and token, or the blocked reason and returns false.
function Start-Instance($extra) {
    $arguments = @("--port", $script:instancePort, "--script", (Join-Path $here "instance\turns.json"),
        "--verdicts", (Join-Path $here "instance\verdicts.json"), "--governance-plugin", $governancePlugin,
        "--messages-model", "tour-model") + $documents + @($extra)
    $info = New-Object System.Diagnostics.ProcessStartInfo
    $info.FileName = $script:instanceExe
    $info.Arguments = ($arguments | ForEach-Object { Format-Argument $_ }) -join " "
    $info.RedirectStandardOutput = $true
    $info.UseShellExecute = $false
    $script:instance = [System.Diagnostics.Process]::Start($info)
    $first = $script:instance.StandardOutput.ReadLine()
    if (-not $first) { $script:blocked = "the scripted instance did not start"; return $false }
    $line = $first | ConvertFrom-Json
    $script:baseUrl = $line.base_url
    $script:pat = $line.pat
    $script:instancePort = [int]($script:baseUrl -replace '^.*:', '')
    return $true
}

function Invoke-SignIn {
    if (Test-Path $project) { Remove-Item -Recurse -Force $project }
    Copy-Item -Recurse (Join-Path $here "workspace") $project
    if ($DryRun) {
        Write-Host "  would start the scripted instance from core at $pinnedRev and sign in with login --stdin"
        $script:signedIn = $true
        return
    }
    # Why: a repository of its own, so the session's snapshots are of the workspace and not of whatever repository
    # the output folder sits in.
    & git -C $project init --quiet | Out-Null
    if (-not (Select-String -Path $binary -Pattern "login --stdin" -SimpleMatch -Quiet)) {
        $script:blocked = "this harness binary does not dispatch login/run (core command module not at the pinned rev)"; return
    }
    $coreHead = ""
    if ($Core) { $coreHead = (& git -C $Core rev-parse HEAD 2>$null) }
    if ($coreHead -ne $pinnedRev) { $script:blocked = "no core checkout at $pinnedRev (-Core) to build the scripted instance from"; return }
    $target = Join-Path $Out ".instance-target"
    # Why: Windows PowerShell turns a native program's stderr into an error record once it is redirected,
    # and "Stop" would end the tour on cargo's first progress line; the exit code is what is checked.
    $ErrorActionPreference = "Continue"
    & cargo build --release --manifest-path (Join-Path $Core "crates\tests\Cargo.toml") -p systemprompt-scripted-instance --target-dir $target *> (Join-Path $Out "instance-build.log")
    $ErrorActionPreference = "Stop"
    if ($LASTEXITCODE -ne 0) { $script:blocked = "scripted instance did not build (instance-build.log)"; return }
    $script:instanceExe = Join-Path $target "release\systemprompt-scripted-instance.exe"
    if (-not (Start-Instance @())) { return }
    $ErrorActionPreference = "Continue"
    $login = $script:pat | & $binary login --stdin --instance $script:baseUrl 2>&1 | ForEach-Object { "$_" }
    $ErrorActionPreference = "Stop"
    $login | Set-Content (Join-Path $Out "login.jsonl") -Encoding utf8
    if ($LASTEXITCODE -ne 0) { $script:blocked = "login --stdin failed (login.jsonl)"; return }
    $script:signedIn = $true
    foreach ($seed in (Get-Content (Join-Path $here "seeds.txt") | Where-Object { $_ -and -not $_.StartsWith("#") })) {
        $name, $mode, $prompts = $seed.Split("|", 3)
        $log = Join-Path $Out "seed-$name.jsonl"
        Invoke-Seed $name $mode $prompts
        $started = Get-Content $log | Where-Object { $_.StartsWith('{"type":"started"') } | Select-Object -First 1
        if ($started) { $script:sessions[$name] = ($started | ConvertFrom-Json).session_id }
    }
}

$states = Get-Content (Join-Path $here "states.txt") | Where-Object { $_ -and -not $_.StartsWith("#") } | ForEach-Object {
    $f = $_.Split("|")
    $why = ""
    if ($f.Count -gt 7) { $why = $f[7] }
    [pscustomobject]@{ Number = $f[0]; Slug = $f[1]; Title = $f[2]; Themes = $f[3].Split(","); Reach = $f[4]; Target = $f[5]; Needs = $f[6]; Why = $why }
}

# The instance phase a row is captured in.
function Get-Phase($needs) {
    if (@("offline", "fault", "refused") -contains $needs) { return $needs }
    return "online"
}

# The states of one instance phase: online, offline, fault or refused. A linked row opens its link in the running
# app; a launched row of a later phase starts the app, waits for it to act on the instance, and captures what it
# settled on.
function Invoke-LinkPass($phase) {
    foreach ($theme in @("light", "dark")) {
        $launched = $false
        foreach ($s in ($states | Where-Object { ($_.Reach -eq "link" -or ($_.Reach -eq "launch" -and $_.Needs -ne "-")) -and $_.Themes -contains $theme -and (Get-Phase $_.Needs) -eq $phase })) {
            if ($s.Needs -ne "-" -and -not $script:signedIn) { Write-Record $s.Number $s.Slug $theme "blocked" "" $script:blocked; continue }
            if ($s.Needs.StartsWith("seed:")) {
                $seed = $s.Needs.Substring(5)
                if ($DryRun) { $script:sessions[$seed] = "ses_dry_run_$seed" }
                if (-not $script:sessions.ContainsKey($seed)) { Write-Record $s.Number $s.Slug $theme "blocked" "" "seed $seed made no session (seed-$seed.jsonl)"; continue }
            }
            if ($s.Reach -eq "launch") {
                if ($DryRun) { Write-Host "    would launch $displayName and wait for it to act on the instance ($theme)" }
                else {
                    if ($launched) { Stop-App; $launched = $false }
                    Set-Theme $theme
                    if (-not (Start-App)) { Write-Record $s.Number $s.Slug $theme "failed" "" "the app did not start"; continue }
                    Start-Sleep -Seconds $Settle
                }
                Save-Capture $s.Number $s.Slug $theme
                if (-not $DryRun) { Stop-App }
                continue
            }
            if (-not $launched -and -not $DryRun) {
                Set-Theme $theme
                if (-not (Start-App)) { Write-Record $s.Number $s.Slug $theme "failed" "" "the app did not start"; continue }
                $launched = $true
            }
            Open-Link (Expand-Target $s.Target)
            Save-Capture $s.Number $s.Slug $theme
        }
        if ($launched) { Stop-App }
    }
}

# The scripted instance stopped and started again on the same port.
function Restart-Instance($extra) {
    Stop-Instance
    if ($DryRun) { Write-Host "  would restart the scripted instance on the same port with: $($extra -join ' ')"; return }
    if (-not $script:signedIn) { return }
    if (-not (Start-Instance $extra)) { $script:signedIn = $false }
}

# A fresh data root signed in to the restarted instance, so its key is the one pinned; every manifest it is served
# carries the fault.
function Invoke-FaultSignIn {
    if ($DryRun) { Write-Host "  would sign a fresh data root in to the restarted instance with login --stdin"; return }
    if (-not $script:signedIn) { return }
    if (Test-Path $dataRoot) { Remove-Item -Recurse -Force $dataRoot }
    $ErrorActionPreference = "Continue"
    $login = $script:pat | & $binary login --stdin --instance $script:baseUrl 2>&1 | ForEach-Object { "$_" }
    $ErrorActionPreference = "Stop"
    $login | Set-Content (Join-Path $Out "login-fault.jsonl") -Encoding utf8
    if ($LASTEXITCODE -ne 0) {
        $script:blocked = "login --stdin to the restarted instance failed (login-fault.jsonl)"
        $script:signedIn = $false
    }
}

$note = ""
if ($DryRun) { $note = ", dry run" }
Write-Host "tour: $($states.Count) states, out $Out$note"
try {
    if (-not $DryRun) {
        if (-not $Installer) {
            $Installer = Get-ChildItem (Join-Path $root "dist") -Filter "$scheme-*-windows-*-setup.exe" | Sort-Object LastWriteTime | Select-Object -Last 1 -ExpandProperty FullName
        }
        if (-not $Installer) { throw "no installer in dist (run packaging\harness\windows\package.ps1)" }
        Stop-App
        $run = Start-Process -FilePath $Installer -ArgumentList @("/S", "/D=$installDir") -Wait -PassThru
        if ($run.ExitCode -ne 0) { throw "silent install exited with $($run.ExitCode)" }
        if (Test-Path $dataRoot) {
            $backup = "$dataRoot.tour-backup-" + (Get-Date -Format "yyyyMMddHHmmss")
            Move-Item $dataRoot $backup
        }
    }

    foreach ($s in ($states | Where-Object Reach -eq "manual")) {
        $walk = "{0} {1} [{2}]" -f $s.Number, $s.Title, ($s.Themes -join ",")
        $why = "no deep link or command reaches it"
        if ($s.Why) { $walk += ": " + $s.Why; $why = $s.Why }
        Add-Content -Path $manual -Value $walk -Encoding utf8
        Write-Record $s.Number $s.Slug ($s.Themes -join ",") "manual" "" $why
    }

    foreach ($theme in @("light", "dark")) {
        foreach ($s in ($states | Where-Object { $_.Reach -eq "launch" -and $_.Needs -eq "-" -and $_.Themes -contains $theme })) {
            if ($DryRun) { Write-Host "    would launch $displayName signed out ($theme)" }
            else {
                Set-Theme $theme
                if (-not (Start-App)) { Write-Record $s.Number $s.Slug $theme "failed" "" "the app did not start"; continue }
            }
            Save-Capture $s.Number $s.Slug $theme
            if (-not $DryRun) { Stop-App }
        }
    }

    Invoke-SignIn
    Invoke-LinkPass "online"
    Stop-Instance
    Invoke-LinkPass "offline"
    Restart-Instance @("--manifest-fault", $manifestFault)
    Invoke-FaultSignIn
    Invoke-LinkPass "fault"
    Restart-Instance @("--pat", $refusedPat)
    Invoke-LinkPass "refused"
} finally {
    if (-not $DryRun) {
        Stop-App
        if ($script:instance) { $script:instance.Kill() }
        if ($backup -and (Test-Path $backup)) {
            if (Test-Path $dataRoot) { Remove-Item -Recurse -Force $dataRoot }
            Move-Item $backup $dataRoot
        }
    }
}

$captured = @(Get-Content $results | Where-Object { $_ -like "*|captured|*" }).Count
$walk = @(Get-Content $manual | Where-Object { $_ }).Count
Write-Host "tour: $captured captured, $($script:failures) failed or blocked, $walk on the manual walk"
if ($script:failures -gt 0) { exit 1 }
exit 0
