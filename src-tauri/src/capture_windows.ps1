# Windows PowerShell 5.1, STA. Output path is provided by DadoNotes.
$ErrorActionPreference = 'Stop'
try {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing

    function Selected-Rectangle($start, $end, $bounds) {
        $x = [Math]::Min($start.X, $end.X)
        $y = [Math]::Min($start.Y, $end.Y)
        $w = [Math]::Abs($end.X - $start.X)
        $h = [Math]::Abs($end.Y - $start.Y)
        return [System.Drawing.Rectangle]::Intersect(
            [System.Drawing.Rectangle]::new($x, $y, $w, $h), $bounds)
    }

    function Save-Selection($bitmap, $rect) {
        if ($rect.Width -lt 3 -or $rect.Height -lt 3) { return $false }
        $crop = $bitmap.Clone($rect, [System.Drawing.Imaging.PixelFormat]::Format32bppRgb)
        try { $crop.Save($env:DADONOTES_CAPTURE, [System.Drawing.Imaging.ImageFormat]::Png) }
        finally { $crop.Dispose() }
        return $true
    }

    $drawing = [System.Drawing.Bitmap].Assembly.Location
    $forms = [System.Windows.Forms.Form].Assembly.Location
    $system = [System.ComponentModel.Component].Assembly.Location
    Add-Type -ReferencedAssemblies @($drawing, $forms, $system) -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Windows.Forms;
public static class DadoDpi {
    [DllImport("user32.dll")] private static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] private static extern bool SetProcessDPIAware();
    public static void Enable() {
        try {
            if (SetThreadDpiAwarenessContext(new IntPtr(-4)) != IntPtr.Zero) return;
        } catch (EntryPointNotFoundException) {}
        SetProcessDPIAware();
    }
}
public sealed class RegionOverlay : Form {
    public RegionOverlay() { DoubleBuffered = true; }
}
'@
    # Test that the overlay type compiled and exercise the real crop/output code,
    # without creating a window or reading the runner's desktop.
    if ($env:DADONOTES_CAPTURE_SELF_TEST -eq '1') {
        if (-not ([System.Windows.Forms.Form].IsAssignableFrom([RegionOverlay]))) { throw 'Incorrect overlay type' }
        $bounds = [System.Drawing.Rectangle]::new(0, 0, 16, 16)
        $rect = Selected-Rectangle ([System.Drawing.Point]::new(8, 9)) ([System.Drawing.Point]::new(-2, 2)) $bounds
        if ($rect.X -ne 0 -or $rect.Y -ne 2 -or $rect.Width -ne 8 -or $rect.Height -ne 7) { throw 'Incorrect clipped reverse selection' }
        $bitmap = [System.Drawing.Bitmap]::new(16, 16, [System.Drawing.Imaging.PixelFormat]::Format32bppRgb)
        try {
            $bitmap.SetPixel(0, 2, [System.Drawing.Color]::Red)
            if (-not (Save-Selection $bitmap $rect)) { throw 'Could not save crop' }
            $testImage = [System.Drawing.Bitmap]::new($env:DADONOTES_CAPTURE)
            try {
                if ($testImage.Width -ne 8 -or $testImage.Height -ne 7 -or $testImage.GetPixel(0, 0).ToArgb() -ne ([System.Drawing.Color]::Red).ToArgb()) {
                    throw 'Incorrect cropped PNG'
                }
            } finally { $testImage.Dispose() }
        } finally { $bitmap.Dispose() }
        exit 0
    }

    # Use the same physical-pixel coordinates for desktop, form, pointer and crop.
    [DadoDpi]::Enable()
    $screen = [System.Windows.Forms.SystemInformation]::VirtualScreen
    if ($screen.Width -le 0 -or $screen.Height -le 0 -or ([long]$screen.Width * $screen.Height) -gt 100000000) {
        throw 'Virtual desktop size is unsupported'
    }

    $canvas = [System.Drawing.Rectangle]::new(0, 0, $screen.Width, $screen.Height)
    $bitmap = [System.Drawing.Bitmap]::new($screen.Width, $screen.Height, [System.Drawing.Imaging.PixelFormat]::Format32bppRgb)
    try {
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        try { $graphics.CopyFromScreen($screen.Location, [System.Drawing.Point]::Empty, $screen.Size, [System.Drawing.CopyPixelOperation]::SourceCopy) }
        finally { $graphics.Dispose() }
        $form = [RegionOverlay]::new()
        try {
            $form.AutoScaleMode = [System.Windows.Forms.AutoScaleMode]::None
            $form.FormBorderStyle = [System.Windows.Forms.FormBorderStyle]::None
            $form.StartPosition = [System.Windows.Forms.FormStartPosition]::Manual
            $form.Bounds = $screen
            $form.TopMost = $true
            $form.ShowInTaskbar = $false
            $form.KeyPreview = $true
            $form.BackgroundImage = $bitmap
            $form.BackgroundImageLayout = [System.Windows.Forms.ImageLayout]::None
            $form.Cursor = [System.Windows.Forms.Cursors]::Cross
            $script:anchor = $null
            $script:selection = [System.Drawing.Rectangle]::Empty
            $script:accepted = $false
            $form.Add_Shown({ param($sender, $eventArgs) $sender.Activate() })
            $form.Add_MouseDown({
                param($sender, $eventArgs)
                if ($eventArgs.Button -eq 'Right') { $sender.Close(); return }
                if ($eventArgs.Button -eq 'Left') {
                    $script:anchor = $eventArgs.Location
                    $sender.Capture = $true
                }
            })
            $form.Add_MouseMove({
                param($sender, $eventArgs)
                if ($null -ne $script:anchor) {
                    $script:selection = Selected-Rectangle $script:anchor $eventArgs.Location $canvas
                    $sender.Invalidate()
                }
            })
            $form.Add_Paint({
                param($sender, $eventArgs)
                if ($script:selection.Width -ge 3 -and $script:selection.Height -ge 3) {
                    $pen = [System.Drawing.Pen]::new([System.Drawing.Color]::DodgerBlue, 2)
                    try { $eventArgs.Graphics.DrawRectangle($pen, $script:selection) }
                    finally { $pen.Dispose() }
                }
            })
            $form.Add_MouseUp({
                param($sender, $eventArgs)
                if ($eventArgs.Button -ne 'Left' -or $null -eq $script:anchor) { return }
                $script:selection = Selected-Rectangle $script:anchor $eventArgs.Location $canvas
                $script:anchor = $null
                $sender.Capture = $false
                $script:accepted = $script:selection.Width -ge 3 -and $script:selection.Height -ge 3
                if ($script:accepted) { $sender.Close() } else { $sender.Invalidate() }
            })
            $form.Add_KeyDown({
                param($sender, $eventArgs)
                if ($eventArgs.KeyCode -eq 'Escape') { $sender.Close() }
            })
            [void]$form.ShowDialog()
            if (-not $script:accepted) { exit 3 }
            if (-not (Save-Selection $bitmap $script:selection)) { exit 3 }
        } finally { $form.Dispose() }
    } finally { $bitmap.Dispose() }
    exit 0
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 2
}
