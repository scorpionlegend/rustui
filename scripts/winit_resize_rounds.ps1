# Real-window resize verification for the winit backend (Windows).
#
# Interacts with the text field at the original size, shrinks the window
# (WindowEvent::Resized), then interacts again at the field's post-resize
# position. Each interaction types unique text, poisons the clipboard with a
# sentinel and copies; the read must equal the typed text, so a stale read
# cannot pass. Focus is re-asserted before each block because another process
# can steal the foreground, which would send keybd_event input elsewhere.
#
# Usage: cargo build -p rustui-backend-winit --example winit_window
#        powershell -File scripts/winit_resize_rounds.ps1

$ErrorActionPreference = "Stop"

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class RustUiResize2Win32 {
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int width, int height, uint flags);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint attach, uint attachTo, bool join);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern IntPtr SetFocus(IntPtr hwnd);
}
"@

function Focus-Window([IntPtr]$hwnd) {
    $foreground = [RustUiResize2Win32]::GetForegroundWindow()
    $foregroundPid = 0
    $targetPid = 0
    $foregroundThread = [RustUiResize2Win32]::GetWindowThreadProcessId($foreground, [ref]$foregroundPid)
    $targetThread = [RustUiResize2Win32]::GetWindowThreadProcessId($hwnd, [ref]$targetPid)
    [void][RustUiResize2Win32]::AttachThreadInput($foregroundThread, $targetThread, $true)
    try {
        [void][RustUiResize2Win32]::SetForegroundWindow($hwnd)
        [void][RustUiResize2Win32]::SetFocus($hwnd)
    }
    finally {
        [void][RustUiResize2Win32]::AttachThreadInput($foregroundThread, $targetThread, $false)
    }
}

function Click-Field([IntPtr]$hwnd, [int]$x, [int]$y) {
    $point = New-Object RustUiResize2Win32+POINT
    $point.X = $x
    $point.Y = $y
    [void][RustUiResize2Win32]::ClientToScreen($hwnd, [ref]$point)
    [void][RustUiResize2Win32]::SetCursorPos($point.X, $point.Y)
    [RustUiResize2Win32]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
    [RustUiResize2Win32]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 400
}

function Read-Clipboard {
    (Get-Clipboard -ErrorAction SilentlyContinue) -join "`n"
}

function Read-ClipboardExpecting([string]$expected, [int]$tries = 12, [int]$delayMs = 150) {
    for ($i = 1; $i -le $tries; $i++) {
        $value = Read-Clipboard
        if ($value -ceq $expected) {
            return [pscustomobject]@{ Ok = $true; Tries = $i }
        }
        Start-Sleep -Milliseconds $delayMs
    }
    return [pscustomobject]@{ Ok = $false; Tries = $tries }
}

function Send-VirtualKey([byte]$vk) {
    [RustUiResize2Win32]::keybd_event($vk, 0, 0, [UIntPtr]::Zero)
    [RustUiResize2Win32]::keybd_event($vk, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 40
}

function Send-ControlKey([byte]$vk) {
    [RustUiResize2Win32]::keybd_event(0x11, 0, 0, [UIntPtr]::Zero)
    [RustUiResize2Win32]::keybd_event($vk, 0, 0, [UIntPtr]::Zero)
    [RustUiResize2Win32]::keybd_event($vk, 0, 2, [UIntPtr]::Zero)
    [RustUiResize2Win32]::keybd_event(0x11, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 80
}

function Type-Text([string]$text) {
    foreach ($character in $text.ToCharArray()) {
        Send-VirtualKey ([byte][int][char]::ToUpperInvariant($character))
    }
}

$exe = "C:\Users\1341Guest\Documents\Projects\RustUI\target\debug\examples\winit_window.exe"
$originalClipboard = Read-Clipboard
$process = Start-Process -FilePath $exe -PassThru

try {
    Start-Sleep -Milliseconds 3000
    $process.Refresh()
    $hwnd = $process.MainWindowHandle
    if ($hwnd -eq [IntPtr]::Zero) {
        throw "RustUI window not found"
    }
    Focus-Window $hwnd
    Start-Sleep -Milliseconds 400

    # Baseline at the original size, then the same interaction after resize.
    Focus-Window $hwnd
    Start-Sleep -Milliseconds 300
    Click-Field $hwnd 120 105
    Send-ControlKey 0x41
    Send-VirtualKey 0x2E
    Type-Text "before1"
    Start-Sleep -Milliseconds 400
    Set-Clipboard -Value "SENTINEL-before"
    Send-ControlKey 0x41
    Send-ControlKey 0x43
    $before = Read-ClipboardExpecting "before1"

    # Shrink the window: WindowEvent::Resized -> relayout.
    $resized = [RustUiResize2Win32]::SetWindowPos($hwnd, [IntPtr]::Zero, 0, 0, 480, 240, 0x0002 -bor 0x0004)
    Start-Sleep -Milliseconds 800
    $rect = New-Object RustUiResize2Win32+RECT
    [void][RustUiResize2Win32]::GetClientRect($hwnd, [ref]$rect)
    $clientSize = "$($rect.Right)x$($rect.Bottom)"
    Focus-Window $hwnd
    Start-Sleep -Milliseconds 300
    $foregroundAfterResize = [RustUiResize2Win32]::GetForegroundWindow()

    # Click the text field at its post-resize position, then type/copy.
    Click-Field $hwnd 60 100
    Send-ControlKey 0x41
    Send-VirtualKey 0x2E
    Start-Sleep -Milliseconds 300
    Type-Text "resized1"
    Start-Sleep -Milliseconds 400
    Set-Clipboard -Value "SENTINEL-resize"
    Send-ControlKey 0x41
    Send-ControlKey 0x43
    $copy = Read-ClipboardExpecting "resized1"
    $rawAfterCopy = Read-Clipboard

    "beforeOk=$($before.Ok) resized=$resized clientSize=$clientSize foregroundAfterResize=$foregroundAfterResize hwnd=$hwnd copyOk=$($copy.Ok) copyTries=$($copy.Tries) rawAfterCopy=$rawAfterCopy"
}
finally {
    if (-not $process.HasExited) {
        Stop-Process -Id $process.Id -Force
    }
    if (-not [string]::IsNullOrEmpty($originalClipboard)) {
        Set-Clipboard -Value $originalClipboard
    }
}
