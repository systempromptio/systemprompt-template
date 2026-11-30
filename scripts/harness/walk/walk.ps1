# walk.ps1: one segment of the scripted walk on Windows. Starts a copy of the
# harness on its own data root (--data-root: no single instance, no tray, its
# own log), lets Rune replay a timed input script in the real window
# (--window-script) and captures the window at the script's marks.
#
# It reads only that process's own window (PrintWindow on the window of the
# process it started, by process id): never the screen, never another
# program, never the installed app. It sends no input; the script is the
# app's own. The only thing it does to the window is move, resize and close it.
#
# Marks the script may carry (a mark's name has no spaces):
#   shot:NAME                 one frame, NAME.png
#   burst:NAME:COUNT:MS       COUNT frames MS apart, NAME-00.png ...
#   size:WxH                  resize the window to W by H points
#
#   walk.ps1 -Exe harness.exe -DataRoot DIR -Out DIR -Script steps\home.json
#            [-Workspace DIR] [-Size 1200x800] [-Theme dark|light]
#            [-Renderer cpu|gpu|auto] [-Timeout 180] [-OnScreen]
#   walk.ps1 -Exe harness.exe -DataRoot DIR -Login http://localhost:8080
#            signs in from DIR\pat.txt (removed afterwards), no window
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$DataRoot,
    [string]$Out = "",
    [string]$Script = "",
    [string]$Workspace = "",
    [string]$Size = "1200x800",
    [string]$Theme = "",
    [string]$Renderer = "",
    [string]$Login = "",
    [int]$Timeout = 180,
    [switch]$OnScreen
)
$ErrorActionPreference = "Stop"

if ($Login) {
    $pat = Join-Path $DataRoot "pat.txt"
    $info = New-Object System.Diagnostics.ProcessStartInfo
    $info.FileName = $Exe
    $info.Arguments = 'login --stdin --instance ' + $Login + ' --data-root "' + $DataRoot + '"'
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::Start($info)
    $p.StandardInput.Write((Get-Content -Raw $pat).Trim())
    $p.StandardInput.Close()
    $stdout = $p.StandardOutput.ReadToEnd()
    $stderr = $p.StandardError.ReadToEnd()
    $p.WaitForExit()
    Remove-Item $pat -Force
    $stdout | Out-File -Encoding utf8 (Join-Path $DataRoot "login.jsonl")
    if ($stderr) { $stderr | Out-File -Encoding utf8 (Join-Path $DataRoot "login.err") }
    "login exit $($p.ExitCode)"
    exit $p.ExitCode
}

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class WalkWin {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int hgt, uint flags);
  public struct RECT { public int L, T, R, B; }
}
"@
[WalkWin]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force $Out | Out-Null
$stdoutFile = Join-Path $Out "stdout.txt"
$stderrFile = Join-Path $Out "stderr.txt"
$eventsFile = Join-Path $Out "events.txt"
Remove-Item $stdoutFile, $stderrFile, $eventsFile -ErrorAction SilentlyContinue

$list = @()
if ($Workspace) { $list += $Workspace }
$list += @("--data-root", $DataRoot, "--size", $Size)
if ($Theme) { $list += @("--theme", $Theme) }
if ($Script) { $list += @("--window-script", $Script) }
$env:HARNESS_LOG = "debug"
if ($Renderer) { $env:HARNESS_RENDERER = $Renderer } else { Remove-Item Env:HARNESS_RENDERER -ErrorAction SilentlyContinue }
$started = Get-Date
$p = Start-Process -FilePath $Exe -ArgumentList $list -RedirectStandardOutput $stdoutFile -RedirectStandardError $stderrFile -PassThru
function Note([string]$line) {
    $at = ((Get-Date) - $started).TotalSeconds.ToString("0.000")
    "$at $line" | Out-File -Encoding utf8 -Append $eventsFile
}
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 300 -and $hwnd -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 100
    if ($p.HasExited) { Note "exited before a window, code $($p.ExitCode)"; "FAIL no window (exit $($p.ExitCode))"; exit 1 }
    $p.Refresh()
    $hwnd = $p.MainWindowHandle
}
if ($hwnd -eq [IntPtr]::Zero) { $p.Kill(); "FAIL no window within 30 s"; exit 1 }
$flags = 0x0004 -bor 0x0010   # SWP_NOZORDER, SWP_NOACTIVATE
# Why: the copy is parked off the visible desktop so it does not sit over the
# owner's work; PrintWindow reads it there all the same.
if (-not $OnScreen) { [WalkWin]::SetWindowPos($hwnd, [IntPtr]::Zero, -30000, -30000, 0, 0, ($flags -bor 0x0001)) | Out-Null }
Note "window $hwnd pid $($p.Id)"

function Shot([string]$name) {
    $r = New-Object WalkWin+RECT
    [WalkWin]::GetWindowRect($hwnd, [ref]$r) | Out-Null
    $w = $r.R - $r.L; $h = $r.B - $r.T
    if ($w -le 0 -or $h -le 0) { Note "shot $name skipped: no size"; return }
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $dc = $g.GetHdc()
    $ok = [WalkWin]::PrintWindow($hwnd, $dc, 2)
    $g.ReleaseHdc($dc)
    $g.Dispose()
    $bmp.Save((Join-Path $Out "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Note ("shot {0} {1}x{2} printed={3}" -f $name, $w, $h, $ok)
}

function Mark([string]$name) {
    $parts = $name.Split(":")
    switch ($parts[0]) {
        "shot" { Start-Sleep -Milliseconds 450; Shot $parts[1] }
        "burst" {
            $count = [int]$parts[2]; $gap = [int]$parts[3]
            for ($k = 0; $k -lt $count; $k++) { Shot ("{0}-{1:00}" -f $parts[1], $k); Start-Sleep -Milliseconds $gap }
        }
        "size" {
            $wh = $parts[1].Split("x")
            $scale = [WalkWin]::GetDpiForWindow($hwnd) / 96.0
            [WalkWin]::SetWindowPos($hwnd, [IntPtr]::Zero, 0, 0, [int]([double]$wh[0] * $scale), [int]([double]$wh[1] * $scale), ($flags -bor 0x0002)) | Out-Null
            Note "size $($parts[1]) at scale $scale"
        }
        default { Note "mark $name" }
    }
}

$result = "FAIL timeout after $Timeout s"
$code = 1
if (-not $Script) {
    Start-Sleep -Seconds 4
    Shot "window"
    $result = "PASS one frame"; $code = 0
} else {
    $stream = New-Object System.IO.FileStream($stdoutFile, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
    $reader = New-Object System.IO.StreamReader($stream)
    $pending = ""
    $deadline = (Get-Date).AddSeconds($Timeout)
    $done = $false
    $newline = [string][char]10
    while (-not $done -and (Get-Date) -lt $deadline) {
        if ($p.HasExited) { $result = "FAIL the app exited, code $($p.ExitCode)"; break }
        $pending += $reader.ReadToEnd()
        while (($nl = $pending.IndexOf($newline)) -ge 0) {
            $line = $pending.Substring(0, $nl).Trim(); $pending = $pending.Substring($nl + 1)
            if ($line.StartsWith("rune-mark ")) { Note $line; Mark ($line.Split(" ")[1]) }
            elseif ($line.StartsWith("rune-script-error")) { Note $line; Shot "error"; $result = "FAIL $line"; $done = $true; break }
            elseif ($line.StartsWith("rune-script-done")) { Note $line; Start-Sleep -Milliseconds 600; $result = "PASS"; $code = 0; $done = $true; break }
        }
        Start-Sleep -Milliseconds 60
    }
    $reader.Dispose()
}
if (-not $p.HasExited) {
    $p.CloseMainWindow() | Out-Null
    if (-not $p.WaitForExit(6000)) { $p.Kill(); Note "killed after close" }
}
Note $result
$result
exit $code
