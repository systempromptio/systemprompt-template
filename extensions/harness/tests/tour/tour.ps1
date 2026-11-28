# tour.ps1: the screenshot tour on Windows (S2-C1; core testing/05-evidence.md section 2), the twin of tour.sh.
#
# Installs the installer packaging/harness/windows/package.ps1 produced, silently, into a tour folder; starts the
# scripted instance (built from a core checkout at the rev extensions/harness/Cargo.toml pins; it lists a plugin that
# owns the governance hooks and answers with the verdicts of instance/verdicts.json); signs in with
# "harness login --stdin"; seeds sessions with "harness run" (seeds.txt; a seed that reverts drives the run's control
# stream); then for each state in states.txt reachable by launch or deep link: brings the window to it, waits,
# captures the window as it draws itself (user32 PrintWindow, so nothing over it on the desktop is in the frame)
# and checks the capture is not blank and matches the window's size.
# States that need the instance out of reach are captured last, after it is stopped; then the instance is restarted on
# the same port and key file serving a manifest whose signature fails, then one older than the manifest the data root
# applied, and once more accepting another personal access token, so the app refuses the stored credential and signs
# out. Every start of the instance signs with the keys in -Out\.instance-keys, so a restart is the same instance to
# the app, enables the Drive extension, and seeds its Drive store with the documents in drive\. States no link reaches go to the manual-walk list with the reason states.txt gives. The user's data root is moved aside for the tour and put back
# after. Same outputs as tour.sh.
#
# Usage:
#   powershell -NoProfile -File extensions\harness\tests\tour\tour.ps1 -Out DIR [-Core DIR] [-Installer PATH]
#        [-DevInstaller PATH] [-Settle SECONDS] [-DryRun]
#
# -DevInstaller is an installer of the Dev channel (package.ps1 -Channel dev). Only that channel sends a prompt link,
# so the rows reached by "prompt" (states.txt) are captured with it, signed in to the same scripted instance, while
# the instance is online; without it they go to the manual-walk list.
param(
    [Parameter(Mandatory = $true)][string]$Out,
    [string]$Core = "",
    [string]$Installer = "",
    [string]$DevInstaller = "",
    [int]$Settle = 4,
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version 3

$here = $PSScriptRoot
$root = (Resolve-Path (Join-Path $here "..\..\..\..")).Path
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

$governancePlugin = "tour-governance"
$localData = [Environment]::GetFolderPath("LocalApplicationData")
if (-not $localData) { $localData = Join-Path $HOME "AppData\Local" }

# The channel the app functions below act on, with that channel's names from systemprompt-harness-brand
# (packaging\harness\windows\package.ps1 gives an installer the same ones).
function Use-App($channel) {
    if ($channel -eq "dev") {
        $script:scheme = "sp-harness-dev"; $script:displayName = "systemprompt Harness Dev"
    } else {
        $script:scheme = "sp-harness"; $script:displayName = "systemprompt Harness"
    }
    $script:dataRoot = Join-Path $localData "systemprompt\$($script:displayName)"
    $script:installDir = Join-Path $localData "$($script:scheme)-tour"
    $script:binary = Join-Path $script:installDir "harness.exe"
}
Use-App "internal"
$cargoToml = Get-Content (Join-Path $root "extensions\harness\Cargo.toml")
$pinnedRev = ($cargoToml | Select-String '^systemprompt-harness = .*rev = "([0-9a-f]+)"').Matches[0].Groups[1].Value
$results = Join-Path $Out "tour.tsv"
$manual = Join-Path $Out "manual-walk.txt"
Set-Content -Path $results -Value "number|slug|theme|status|file|note" -Encoding utf8
Set-Content -Path $manual -Value $null -Encoding utf8
$script:failures = 0
$syncWait = 60
$script:sessions = @{}
$script:signedIn = $false
$script:blocked = ""
$script:proc = $null
$script:devSignedIn = $false
$script:devBlocked = ""
$script:devBackup = ""
$script:signedOutDone = $false
$noDev = "no Dev-channel installer given (-DevInstaller), and only that channel sends a prompt link"
$project = Join-Path $Out ".workspace"
$keysFile = Join-Path $Out ".instance-keys"
$backup = ""
$instance = $null
$script:instanceExe = ""
$script:instancePort = 0
$script:baseUrl = ""
$script:pat = ""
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
    Add-Type -ReferencedAssemblies System.Drawing @"
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class TourWin {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int attribute, out RECT r, int size);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int command);
    [DllImport("user32.dll")] public static extern bool EnableWindow(IntPtr h, bool enable);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint message, IntPtr w, IntPtr l);
    // Why: PrintWindow with PW_RENDERFULLCONTENT (2) asks the window to draw itself, so whatever lies over it on
    // the desktop is not in the frame; it draws the whole window rectangle, invisible resize border included, and
    // the frame as drawn (DWMWA_EXTENDED_FRAME_BOUNDS, 9) is cut out of it.
    public static Bitmap Grab(IntPtr h) {
        // Why: a minimised window has no frame to draw; SW_SHOWNOACTIVATE (4) puts it back without giving it the
        // keyboard, so a key typed at the machine still cannot answer a dock.
        if (IsIconic(h)) { ShowWindow(h, 4); System.Threading.Thread.Sleep(800); }
        RECT win;
        if (!GetWindowRect(h, out win)) { return null; }
        RECT frame;
        if (DwmGetWindowAttribute(h, 9, out frame, 16) != 0) { frame = win; }
        if (win.Right - win.Left < 1 || win.Bottom - win.Top < 1) { return null; }
        using (Bitmap full = new Bitmap(win.Right - win.Left, win.Bottom - win.Top)) {
            bool drawn;
            using (Graphics g = Graphics.FromImage(full)) {
                IntPtr dc = g.GetHdc();
                try { drawn = PrintWindow(h, dc, 2); } finally { g.ReleaseHdc(dc); }
            }
            if (!drawn) { return null; }
            Rectangle crop = new Rectangle(frame.Left - win.Left, frame.Top - win.Top, frame.Right - frame.Left, frame.Bottom - frame.Top);
            crop.Intersect(new Rectangle(0, 0, full.Width, full.Height));
            if (crop.Width < 1 || crop.Height < 1) { return null; }
            return full.Clone(crop, full.PixelFormat);
        }
    }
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
        # Why: the window is never brought to the front; a key typed at the machine would reach the focused window
        # and could answer the permission or question dock a row is showing (Enter allows once).
        try { $bitmap = [TourWin]::Grab($handle) }
        catch { Write-Record $number $slug $theme "failed" "" ("the capture threw: " + $_.Exception.Message); return }
        if ($null -eq $bitmap) { Write-Record $number $slug $theme "failed" "" "the window has no frame to draw or did not draw itself (PrintWindow)"; return }
        $w = $bitmap.Width; $h = $bitmap.Height
        $bitmap.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
        $bitmap.Dispose()
    }
    $problem = Test-Capture $file $w $h
    if ($problem) { Write-Record $number $slug $theme "failed" (Split-Path $file -Leaf) $problem }
    else { Write-Record $number $slug $theme "captured" (Split-Path $file -Leaf) "" }
}

function Set-Theme($theme) {
    New-Item -ItemType Directory -Force (Join-Path $dataRoot "state") | Out-Null
    Set-Content -Path (Join-Path $dataRoot "state\ui-settings.json") -Value ('{"scheme":"' + $theme + '"}') -Encoding ascii
}

# The app started, the links given as start-up arguments.
function Start-App($links = @()) {
    if (@($links).Count -gt 0) { $script:proc = Start-Process -FilePath $binary -ArgumentList @($links | ForEach-Object { Format-Argument $_ }) -PassThru }
    else { $script:proc = Start-Process -FilePath $binary -PassThru }
    for ($i = 0; $i -lt 30; $i++) {
        Start-Sleep -Seconds 1
        $script:proc.Refresh()
        if ($script:proc.MainWindowHandle -ne [IntPtr]::Zero) {
            # Why: a disabled window takes no mouse or keyboard input, so a pointer resting over it draws no hover
            # and a click or key at the machine cannot change what a row shows; links still reach the app.
            [TourWin]::EnableWindow($script:proc.MainWindowHandle, $false) | Out-Null
            # Why: the pointer may have been over the window as it opened; WM_MOUSELEAVE (0x02A3) ends that hover,
            # which no later pointer message would, so no tooltip or hover follows the rows under that spot.
            [TourWin]::PostMessage($script:proc.MainWindowHandle, 0x02A3, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
            Start-Sleep -Seconds $Settle
            return $true
        }
    }
    return $false
}

function Stop-App {
    Get-Process -Name harness -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $binary } | ForEach-Object {
        # Why: a disabled window is never asked to close, so it is enabled again first.
        if ($_.MainWindowHandle -ne [IntPtr]::Zero) { [TourWin]::EnableWindow($_.MainWindowHandle, $true) | Out-Null }
        $_.CloseMainWindow() | Out-Null
        if (-not $_.WaitForExit(10000)) { $_.Kill() }
    }
}

# The lines of the app's log that report a failed sync; the governance rows wait for one more than were there
# before the app started, because the error shows only once the sync attempt gives up on the instance.
function Get-SyncFailures {
    $logs = Join-Path $dataRoot "logs"
    if (-not (Test-Path $logs)) { return 0 }
    return @(Get-ChildItem -File -Filter "*.log" $logs | Select-String -SimpleMatch "sync failed").Count
}

# Waits up to $syncWait seconds for the app to log a sync failure after $before; false when none came.
function Wait-SyncFailure($before) {
    for ($i = 0; $i -lt $syncWait; $i++) {
        if ((Get-SyncFailures) -gt $before) { Start-Sleep -Seconds 1; return $true }
        Start-Sleep -Seconds 1
    }
    return $false
}

# Each link of an expanded target (states.txt), in order.
function Open-Links($target) {
    foreach ($link in ($target -split " ;; ")) {
        if ($DryRun) { Write-Host "    would open $($scheme)://$link"; continue }
        Start-Process "$($scheme)://$link"
        Start-Sleep -Seconds $Settle
    }
}

# True when the target's last link opens a picker or a revert confirmation, which stays open.
function Test-LeavesOverlay($target) {
    $last = @($target -split " ;; ")[-1]
    return ($last.StartsWith("picker?") -or $last.StartsWith("revert?"))
}

function Expand-Target($target) {
    $target = $target.Replace("{project}", $project).Replace("{instance}", $script:baseUrl)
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
        "--messages-model", "tour-model", "--keys", $keysFile, "--extension", "drive") + $documents + @($extra)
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
    # Why: each tour is a new instance to the fresh data root; every restart after this keeps the keys.
    if (Test-Path $keysFile) { Remove-Item -Force $keysFile }
    if (-not (Start-Instance @())) { return }
    Invoke-SignedOutPass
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

# The launch rows with needs "-", on the fresh data root while the scripted instance runs and nothing has signed in;
# a row's link is given at launch, so a sign-in link names the scripted instance and the build's default instance is
# never contacted.
function Invoke-SignedOutPass {
    $script:signedOutDone = $true
    foreach ($theme in @("light", "dark")) {
        foreach ($s in ($states | Where-Object { $_.Reach -eq "launch" -and $_.Needs -eq "-" -and $_.Themes -contains $theme })) {
            $links = @()
            if ($s.Target -ne "-") {
                if ($s.Target.Contains("{instance}") -and -not $script:baseUrl -and -not $DryRun) {
                    Write-Record $s.Number $s.Slug $theme "blocked" "" $script:blocked; continue
                }
                $links = @("$($scheme)://" + (Expand-Target $s.Target))
            }
            if ($DryRun) { Write-Host "    would launch $displayName signed out ($theme) $($links -join ' ')" }
            else {
                Set-Theme $theme
                if (-not (Start-App $links)) { Write-Record $s.Number $s.Slug $theme "failed" "" "the app did not start"; continue }
            }
            Save-Capture $s.Number $s.Slug $theme
            if (-not $DryRun) { Stop-App }
        }
    }
}

# The instance phase a row is captured in.
function Get-Phase($needs) {
    if (@("offline", "fault", "stale", "refused") -contains $needs) { return $needs }
    return "online"
}

# The states of one instance phase: online, offline, fault, stale or refused. A linked row opens its link in the running
# app; a launched row of a later phase starts the app, waits for it to act on the instance, and captures what it
# settled on.
function Invoke-LinkPass($phase) {
    $waitSync = @("offline", "fault", "stale") -contains $phase
    $syncMark = 0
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
                $syncMark = Get-SyncFailures
                Set-Theme $theme
                # Why: the app starts in the project it opens by default; a row captured after a restart shows the
                # tour workspace and its sessions only when the start names it.
                $atStart = @()
                if (Test-Path $project) { $atStart = @("$($scheme)://" + (Expand-Target "open?dir={project}")) }
                if (-not (Start-App $atStart)) { Write-Record $s.Number $s.Slug $theme "failed" "" "the app did not start"; continue }
                $launched = $true
            }
            Open-Links (Expand-Target $s.Target)
            if ($waitSync -and -not $DryRun -and -not (Wait-SyncFailure $syncMark)) {
                Write-Record $s.Number $s.Slug $theme "failed" "" "the app logged no sync result within $syncWait seconds"
                continue
            }
            Save-Capture $s.Number $s.Slug $theme
            if ((Test-LeavesOverlay $s.Target) -and -not $DryRun) { Stop-App; $launched = $false }
        }
        if ($launched) { Stop-App }
    }
}

# Installs the current channel's installer silently into its tour folder; throws when the install fails.
function Install-App($path) {
    Stop-App
    $run = Start-Process -FilePath $path -ArgumentList @("/S", "/D=$($script:installDir)") -Wait -PassThru
    if ($run.ExitCode -ne 0) { throw "silent install of $path exited with $($run.ExitCode)" }
}

# The Dev installer installed, its own data root moved aside, and signed in to the running scripted instance with
# the token the internal build signed in with.
function Invoke-DevSignIn {
    if ($DryRun) {
        Write-Host "  would install the Dev installer $DevInstaller and sign it in with login --stdin"
        $script:devSignedIn = $true
        return
    }
    if (-not $script:signedIn) { $script:devBlocked = $script:blocked; return }
    Use-App "dev"
    try {
        Install-App $DevInstaller
        if (Test-Path $script:dataRoot) {
            $script:devBackup = "$($script:dataRoot).tour-backup-" + (Get-Date -Format "yyyyMMddHHmmss")
            Move-Item $script:dataRoot $script:devBackup
        }
        $ErrorActionPreference = "Continue"
        $login = $script:pat | & $script:binary login --stdin --instance $script:baseUrl 2>&1 | ForEach-Object { "$_" }
        $ErrorActionPreference = "Stop"
        $login | Set-Content (Join-Path $Out "login-dev.jsonl") -Encoding utf8
        if ($LASTEXITCODE -eq 0) { $script:devSignedIn = $true }
        else { $script:devBlocked = "login --stdin of the Dev build failed (login-dev.jsonl)" }
    } catch {
        $script:devBlocked = "the Dev installer did not install: $($_.Exception.Message)"
    } finally {
        Use-App "internal"
    }
}

# The rows reached by a prompt link, in the Dev build. Each starts the app, opens a new session in the tour
# workspace, sends the row's prompt link, waits for the scripted reply to raise what the row shows, captures it and
# quits, so the pending ask or question ends with the process. Every row takes the next turns of
# instance\turns.json, in the order this pass visits them.
function Invoke-PromptPass {
    foreach ($theme in @("light", "dark")) {
        foreach ($s in ($states | Where-Object { $_.Reach -eq "prompt" -and $_.Themes -contains $theme })) {
            if (-not $script:devSignedIn) { Write-Record $s.Number $s.Slug $theme "blocked" "" $script:devBlocked; continue }
            Use-App "dev"
            try {
                if (-not $DryRun) {
                    Set-Theme $theme
                    if (-not (Start-App)) { Write-Record $s.Number $s.Slug $theme "failed" "" "the Dev app did not start"; continue }
                }
                Open-Links (Expand-Target "new?dir={project}")
                Open-Links (Expand-Target $s.Target)
                if (-not $DryRun) { Start-Sleep -Seconds $Settle }
                Save-Capture $s.Number $s.Slug $theme
                if (-not $DryRun) { Stop-App }
            } finally {
                Use-App "internal"
            }
        }
    }
}

# The scripted instance stopped and started again on the same port and key file.
function Restart-Instance($extra) {
    Stop-Instance
    if ($DryRun) { Write-Host "  would restart the scripted instance on the same port with: $($extra -join ' ')"; return }
    if (-not $script:signedIn) { return }
    if (-not (Start-Instance $extra)) { $script:signedIn = $false }
}


$note = ""
if ($DryRun) { $note = ", dry run" }
Write-Host "tour: $($states.Count) states, out $Out$note"
try {
    if (-not $DryRun) {
        if (-not $Installer) {
            # Why: the filter alone also matches the canary and Dev installers, whose names extend the scheme.
            $Installer = Get-ChildItem (Join-Path $root "dist") -Filter "$scheme-*-windows-*-setup.exe" | Where-Object { $_.Name -match "^$([regex]::Escape($scheme))-[0-9]" } | Sort-Object LastWriteTime | Select-Object -Last 1 -ExpandProperty FullName
        }
        if (-not $Installer) { throw "no installer in dist (run packaging\harness\windows\package.ps1)" }
        Install-App $Installer
        if (Test-Path $dataRoot) {
            $backup = "$dataRoot.tour-backup-" + (Get-Date -Format "yyyyMMddHHmmss")
            Move-Item $dataRoot $backup
        }
    }

    foreach ($s in ($states | Where-Object { $_.Reach -eq "prompt" -and -not $DevInstaller })) {
        Add-Content -Path $manual -Value ("{0} {1} [{2}]: {3}" -f $s.Number, $s.Title, ($s.Themes -join ","), $noDev) -Encoding utf8
        Write-Record $s.Number $s.Slug ($s.Themes -join ",") "manual" "" $noDev
    }
    foreach ($s in ($states | Where-Object Reach -eq "manual")) {
        $walk = "{0} {1} [{2}]" -f $s.Number, $s.Title, ($s.Themes -join ",")
        $why = "no deep link or command reaches it"
        if ($s.Why) { $walk += ": " + $s.Why; $why = $s.Why }
        Add-Content -Path $manual -Value $walk -Encoding utf8
        Write-Record $s.Number $s.Slug ($s.Themes -join ",") "manual" "" $why
    }

    Invoke-SignIn
    if (-not $script:signedOutDone) { Invoke-SignedOutPass }
    Invoke-LinkPass "online"
    if ($DevInstaller) {
        Invoke-DevSignIn
        Invoke-PromptPass
    }
    Stop-Instance
    Invoke-LinkPass "offline"
    Restart-Instance @("--manifest-fault", "bad-signature")
    Invoke-LinkPass "fault"
    # Why: the data root keeps the healthy manifest the online phase applied (a refused signature applies nothing),
    # so an older version is refused against it.
    Restart-Instance @("--manifest-fault", "stale-version")
    Invoke-LinkPass "stale"
    Restart-Instance @("--pat", $refusedPat)
    Invoke-LinkPass "refused"
} finally {
    if (-not $DryRun) {
        if ($DevInstaller) {
            Use-App "dev"
            Stop-App
            if ($script:devBackup -and (Test-Path $script:devBackup)) {
                if (Test-Path $script:dataRoot) { Remove-Item -Recurse -Force $script:dataRoot }
                Move-Item $script:devBackup $script:dataRoot
            }
            Use-App "internal"
        }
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
