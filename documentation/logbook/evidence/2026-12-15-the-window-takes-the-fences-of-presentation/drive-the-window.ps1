# Drives the window of the interactive configurator through minimise, restore, hide, show and two
# resizes, and records its standard error, the title at each step and a picture after each step.
# Run from Windows, with the debug build, which turns on the validation layers when present:
#   pwsh -ExecutionPolicy Bypass -File drive-the-window.ps1 -Executable <configurator-interactive.exe> -Pictures <folder>
param(
    [Parameter(Mandatory)] [string] $Executable,
    [Parameter(Mandatory)] [string] $Pictures
)
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Window {
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int command);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr context, uint flags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr window, StringBuilder text, int length);
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    public delegate bool Visit(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] public static extern bool EnumWindows(Visit visit, IntPtr data);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    // The visible top-level window of the process that has a title: Windows also gives it an input
    // method window, and winit a helper window of 6 by 6 pixels, neither of them with a title.
    public static IntPtr Of(uint process) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((window, data) => {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner == process && IsWindowVisible(window) && Title(window).Length > 0) { found = window; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
    public static string Title(IntPtr window) {
        var text = new StringBuilder(512);
        GetWindowText(window, text, text.Capacity);
        return text.ToString();
    }
}
'@

New-Item -ItemType Directory -Force $Pictures | Out-Null
$errors = Join-Path $Pictures 'stderr.txt'
# The loader writes the layers that it inserts, so the record shows that validation ran.
$env:VK_LOADER_DEBUG = 'layer'
$process = Start-Process -FilePath $Executable -RedirectStandardError $errors -PassThru
$window = [IntPtr]::Zero
foreach ($attempt in 1..200) {
    Start-Sleep -Milliseconds 100
    $window = [Window]::Of([uint32]$process.Id)
    if ($window -ne [IntPtr]::Zero) { break }
}
if ($window -eq [IntPtr]::Zero) { throw 'no window within 20 s' }

function Show-Step([string] $name) {
    $rect = New-Object Window+Rect
    [void][Window]::GetWindowRect($window, [ref]$rect)
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    $picture = ''
    if ($width -gt 0 -and $height -gt 0) {
        $bitmap = New-Object System.Drawing.Bitmap $width, $height
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $context = $graphics.GetHdc()
        # 2: PW_RENDERFULLCONTENT, which also takes what the graphics card drew.
        [void][Window]::PrintWindow($window, $context, 2)
        $graphics.ReleaseHdc($context)
        $picture = Join-Path $Pictures "$name.png"
        $bitmap.Save($picture)
        $graphics.Dispose()
        $bitmap.Dispose()
    }
    '{0,-10} {1,5}x{2,-5} {3}' -f $name, $width, $height, [Window]::Title($window)
}

# ShowWindow commands: 0 hide, 5 show, 6 minimise, 9 restore.
Start-Sleep -Seconds 3; Show-Step 'shown'
[void][Window]::ShowWindow($window, 6); Start-Sleep -Seconds 2; Show-Step 'minimised'
[void][Window]::ShowWindow($window, 9); Start-Sleep -Seconds 2; Show-Step 'restored'
[void][Window]::ShowWindow($window, 0); Start-Sleep -Seconds 3; Show-Step 'hidden'
[void][Window]::ShowWindow($window, 5); Start-Sleep -Seconds 2; Show-Step 'unhidden'
# 0x0016: SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE.
[void][Window]::SetWindowPos($window, [IntPtr]::Zero, 0, 0, 1280, 800, 0x0016); Start-Sleep -Seconds 2; Show-Step 'larger'
[void][Window]::SetWindowPos($window, [IntPtr]::Zero, 0, 0, 420, 300, 0x0016); Start-Sleep -Seconds 2; Show-Step 'smaller'

# 0x0010: WM_CLOSE.
[void][Window]::PostMessage($window, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
if (-not $process.WaitForExit(10000)) { $process.Kill(); throw 'still running 10 s after closing' }
"exit code $($process.ExitCode)"
$lines = Get-Content $errors
'--- layers that the loader inserted'
$lines | Select-String -SimpleMatch 'Insert instance layer' | ForEach-Object { $_.Line.Trim() }
'--- lines of the program'
$lines | Where-Object { $_ -notmatch '^(LAYER|INFO|DEBUG|WARNING|ERROR)?\s*\|?\s*(LAYER|INFO|DEBUG|DRIVER):' -and $_ -notmatch '^\s*$' -and $_ -notmatch '^\[Vulkan Loader\]' }
