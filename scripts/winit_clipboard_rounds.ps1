# Real-window clipboard verification for the winit backend (Windows).
#
# Why this exists: the original smoke script used WScript.Shell SendKeys and
# then compared the clipboard against values it had itself written, so later
# rounds "passed" by reading stale clipboard content. Diagnosis with this
# script showed that SendKeys never reaches the winit window in this
# environment: every read stayed at the per-round sentinel, in every round.
# Typing with keybd_event after an AttachThreadInput-based focus delivers the
# input reliably, and with a unique text and a fresh sentinel per round a
# stale read cannot pass.
#
# Usage: cargo build -p rustui-backend-winit --example winit_window
#        powershell -File scripts/winit_clipboard_rounds.ps1
#
# Each round clicks the text field, clears it, types unique text, poisons the
# clipboard with a sentinel, then selects all and copies. The read must equal
# that round's text on the first attempt; the bounded retry only exists to
# distinguish a late write (a race: the value appears later) from no write
# (the value never changes).

$ErrorActionPreference = "Stop"

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class RustUiClipboardRoundsWin32 {
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint attach, uint attachTo, bool join);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern IntPtr SetFocus(IntPtr hwnd);
}
"@

function Focus-Window([IntPtr]$hwnd) {
    $foreground = [RustUiClipboardRoundsWin32]::GetForegroundWindow()
    $foregroundPid = 0
    $targetPid = 0
    $foregroundThread = [RustUiClipboardRoundsWin32]::GetWindowThreadProcessId($foreground, [ref]$foregroundPid)
    $targetThread = [RustUiClipboardRoundsWin32]::GetWindowThreadProcessId($hwnd, [ref]$targetPid)
    [void][RustUiClipboardRoundsWin32]::AttachThreadInput($foregroundThread, $targetThread, $true)
    try {
        [void][RustUiClipboardRoundsWin32]::SetForegroundWindow($hwnd)
        [void][RustUiClipboardRoundsWin32]::SetFocus($hwnd)
    }
    finally {
        [void][RustUiClipboardRoundsWin32]::AttachThreadInput($foregroundThread, $targetThread, $false)
    }
}

function Click-Field([IntPtr]$hwnd, [int]$x, [int]$y) {
    $point = New-Object RustUiClipboardRoundsWin32+POINT
    $point.X = $x
    $point.Y = $y
    [void][RustUiClipboardRoundsWin32]::ClientToScreen($hwnd, [ref]$point)
    [void][RustUiClipboardRoundsWin32]::SetCursorPos($point.X, $point.Y)
    [RustUiClipboardRoundsWin32]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
    [RustUiClipboardRoundsWin32]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 400
}

function Read-Clipboard {
    (Get-Clipboard -ErrorAction SilentlyContinue) -join "`n"
}

function Read-ClipboardExpecting([string]$expected, [int]$tries = 12, [int]$delayMs = 150) {
    $reads = New-Object System.Collections.Generic.List[string]
    for ($i = 1; $i -le $tries; $i++) {
        $value = Read-Clipboard
        $reads.Add("[$i]=${value}")
        if ($value -ceq $expected) {
            return [pscustomobject]@{ Ok = $true; Tries = $i; Reads = ($reads -join ' ') }
        }
        Start-Sleep -Milliseconds $delayMs
    }
    return [pscustomobject]@{ Ok = $false; Tries = $tries; Reads = ($reads -join ' ') }
}

function Send-VirtualKey([byte]$vk) {
    [RustUiClipboardRoundsWin32]::keybd_event($vk, 0, 0, [UIntPtr]::Zero)
    [RustUiClipboardRoundsWin32]::keybd_event($vk, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 40
}

function Send-ControlKey([byte]$vk) {
    [RustUiClipboardRoundsWin32]::keybd_event(0x11, 0, 0, [UIntPtr]::Zero)
    [RustUiClipboardRoundsWin32]::keybd_event($vk, 0, 0, [UIntPtr]::Zero)
    [RustUiClipboardRoundsWin32]::keybd_event($vk, 0, 2, [UIntPtr]::Zero)
    [RustUiClipboardRoundsWin32]::keybd_event(0x11, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 80
}

function Type-Text([string]$text) {
    foreach ($character in $text.ToCharArray()) {
        $upper = [char]::ToUpperInvariant($character)
        Send-VirtualKey ([byte][int]$upper)
    }
}

$exe = "C:\Users\1341Guest\Documents\Projects\RustUI\target\debug\examples\winit_window.exe"
$originalClipboard = Read-Clipboard
$process = Start-Process -FilePath $exe -PassThru
$failed = $false

try {
    Start-Sleep -Milliseconds 3000
    $process.Refresh()
    $hwnd = $process.MainWindowHandle
    if ($hwnd -eq [IntPtr]::Zero) {
        throw "RustUI window not found"
    }
    Focus-Window $hwnd
    Start-Sleep -Milliseconds 400

    $rounds = @(
        @{ Name = "round1"; Text = "alphaone" },
        @{ Name = "round2"; Text = "bravotwo" },
        @{ Name = "round3"; Text = "charlie3" }
    )

    foreach ($round in $rounds) {
        $text = $round.Text
        $sentinel = "SENTINEL-$($round.Name)"

        Click-Field $hwnd 120 105
        Send-ControlKey 0x41   # Ctrl+A
        Send-VirtualKey 0x2E   # Delete
        Start-Sleep -Milliseconds 300

        Type-Text $text
        Start-Sleep -Milliseconds 400

        Set-Clipboard -Value $sentinel

        Send-ControlKey 0x41   # Ctrl+A
        Send-ControlKey 0x43   # Ctrl+C
        $copy = Read-ClipboardExpecting $text

        Send-VirtualKey 0x2E
        Send-ControlKey 0x56   # Ctrl+V
        Start-Sleep -Milliseconds 300
        Set-Clipboard -Value "$sentinel-paste"
        Send-ControlKey 0x41
        Send-ControlKey 0x43
        $paste = Read-ClipboardExpecting $text

        "$($round.Name): text=$text copyOk=$($copy.Ok) copyTries=$($copy.Tries) pasteOk=$($paste.Ok) pasteTries=$($paste.Tries)"
        if (-not $copy.Ok) {
            "  copyReads=$($copy.Reads)"
            $failed = $true
        }
        if (-not $paste.Ok) {
            "  pasteReads=$($paste.Reads)"
            $failed = $true
        }
    }
}
finally {
    if (-not $process.HasExited) {
        Stop-Process -Id $process.Id -Force
    }
    if (-not [string]::IsNullOrEmpty($originalClipboard)) {
        Set-Clipboard -Value $originalClipboard
    }
}

if ($failed) {
    exit 1
}
