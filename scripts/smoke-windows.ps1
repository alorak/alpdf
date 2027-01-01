# Installs the built setup on a real Windows and checks the path a user takes from
# Explorer: launch -> argument -> page -> PDF.js -> IndexedDB, then a second launch,
# closing and reopening. Uses the archive of the current user; meant for CI.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
New-Item -ItemType Directory -Force smoke | Out-Null
$store = Join-Path $env:LOCALAPPDATA "com.alorak.alpdf"

@'
import { createPdfFixture } from "../web/tests/helpers/pdf-fixtures.mjs";
import { writeFileSync } from "node:fs";
writeFileSync("smoke/first.pdf", createPdfFixture(3, { prefix: "FIRST" }));
writeFileSync("smoke/second.pdf", createPdfFixture(5, { prefix: "SECOND" }));
'@ | Set-Content smoke/fixtures.mjs
node smoke/fixtures.mjs
if ($LASTEXITCODE) { throw "fixtures failed" }

function Save-Screen($name) {
  try {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
    [System.Drawing.Graphics]::FromImage($image).CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save((Join-Path $PWD "smoke/$name.png"))
  } catch { Write-Host "no screenshot: $_" }
}
function Get-Sha($path) {
  # WebView2 keeps its files open.
  $stream = [IO.File]::Open($path, "Open", "Read", "ReadWrite, Delete")
  try { return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)) } finally { $stream.Dispose() }
}
function Test-Stored($pdf) {
  $want = Get-Sha (Resolve-Path $pdf).Path
  $size = (Get-Item $pdf).Length
  foreach ($file in Get-ChildItem $store -Recurse -File -ErrorAction SilentlyContinue | Where-Object Length -EQ $size) {
    try { if ((Get-Sha $file.FullName) -eq $want) { return $true } } catch { }
  }
  return $false
}
function Wait-For($what, $test) {
  foreach ($second in 1..60) {
    if (& $test) { Write-Host "ok: $what"; return }
    Start-Sleep 1
  }
  Save-Screen failure
  Get-ChildItem $store -Recurse -File -ErrorAction SilentlyContinue | Where-Object FullName -Match "IndexedDB" | ForEach-Object { Write-Host $_.FullName $_.Length }
  throw "FAILED: $what"
}
# Tauri and its plugins own invisible helper windows that Windows reports as
# visible, so Process.MainWindowHandle is no help: look for the title instead.
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Win {
  delegate bool Each(IntPtr window, IntPtr data);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr data);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int size);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
  public static IntPtr Shown(int process) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((window, data) => {
      uint owner; GetWindowThreadProcessId(window, out owner);
      var title = new StringBuilder(64); GetWindowText(window, title, 64);
      if (owner != process || title.ToString() != "alpdf" || !IsWindowVisible(window)) return true;
      found = window; return false;
    }, IntPtr.Zero);
    return found;
  }
  public static void Close(IntPtr window) { PostMessage(window, 0x0010, IntPtr.Zero, IntPtr.Zero); }
}
"@
function Get-App { @(Get-Process alpdf -ErrorAction SilentlyContinue) }
function Test-Window($shown) {
  $app = Get-App
  $app.Count -eq 1 -and ([Win]::Shown($app[0].Id) -ne [IntPtr]::Zero) -eq $shown
}

$setup = Get-ChildItem src-tauri/target/release/bundle/nsis/*-setup.exe | Select-Object -First 1
Start-Process $setup.FullName -ArgumentList "/S" -Wait
$exe = Join-Path $env:LOCALAPPDATA "alpdf\alpdf.exe"
Wait-For "installed" { Test-Path $exe }

Start-Process $exe -ArgumentList "smoke\first.pdf"
Wait-For "first PDF stored" { Test-Stored smoke/first.pdf }
Start-Sleep 3; Save-Screen first
# A relative name from another folder reaches the running app.
Start-Process $exe -ArgumentList "second.pdf" -WorkingDirectory (Resolve-Path smoke).Path
Wait-For "second PDF stored" { Test-Stored smoke/second.pdf }
if (-not (Test-Stored smoke/first.pdf)) { throw "FAILED: first PDF was replaced" }
Wait-For "one process with a window" { Test-Window $true }
Start-Sleep 3; Save-Screen second

[Win]::Close([Win]::Shown((Get-App)[0].Id))
Wait-For "closing the window ends the app" { (Get-App).Count -eq 0 }
Start-Process $exe
Wait-For "the app opens again" { Test-Window $true }
if (-not ((Test-Stored smoke/first.pdf) -and (Test-Stored smoke/second.pdf))) { throw "FAILED: the PDFs did not stay" }
Start-Sleep 2; Save-Screen reopened

# Only for looking at: File menu, details, About and the dark theme.
try {
  $shell = New-Object -ComObject WScript.Shell
  $null = $shell.AppActivate((Get-App)[0].Id); Start-Sleep 1
  $shell.SendKeys("^o"); Start-Sleep 3; Save-Screen open-dialog; $shell.SendKeys("{ESC}"); Start-Sleep 1
  $shell.SendKeys("^i"); Start-Sleep 2; Save-Screen details; $shell.SendKeys("{ESC}"); Start-Sleep 1
  # The web view's own print dialog with the untouched PDF.
  $shell.SendKeys("^p"); Start-Sleep 6; Save-Screen print-dialog; $shell.SendKeys("{ESC}"); Start-Sleep 2
  # The menu bar takes the keys a moment after F10.
  $shell.SendKeys("{F10}"); Start-Sleep 1; $shell.SendKeys("{DOWN}"); Start-Sleep 1; Save-Screen file-menu
  $shell.SendKeys("{ESC}{ESC}"); Start-Sleep 1
  $shell.SendKeys("{F10}"); Start-Sleep 1; $shell.SendKeys("{RIGHT}{RIGHT}{RIGHT}{DOWN}"); Start-Sleep 1; Save-Screen help-menu
  $shell.SendKeys("{DOWN}{ENTER}"); Start-Sleep 2; Save-Screen about
  $shell.SendKeys("{TAB}{ENTER}"); Start-Sleep 5; Save-Screen update-check; $shell.SendKeys("{ESC}"); Start-Sleep 1; $shell.SendKeys("{ESC}"); Start-Sleep 1
  $shell.SendKeys("^+l"); Start-Sleep 2; Save-Screen library
  $shell.SendKeys("^+l"); Start-Sleep 2
  $shell.SendKeys("^{-}"); Start-Sleep 1; $shell.SendKeys("^{-}"); Start-Sleep 2; Save-Screen zoomed-out
  $shell.SendKeys("^1"); Start-Sleep 2; Save-Screen fit-width
  $shell.SendKeys("{F11}"); Start-Sleep 3; Save-Screen fullscreen
  $shell.SendKeys("{F11}"); Start-Sleep 3; Save-Screen after-fullscreen
  $theme = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"
  Set-ItemProperty $theme AppsUseLightTheme 0
  Get-App | Stop-Process -Force; Start-Sleep 2
  Start-Process $exe; Start-Sleep 8; Save-Screen dark
} catch { Write-Host "extra screenshots skipped: $_" }

# The page has the focus here, where Windows does not run menu shortcuts itself.
function Send-ToApp($keys) {
  $app = Get-App
  if ($app.Count -ne 1 -or -not $shell.AppActivate($app[0].Id)) { return }
  Start-Sleep 1; $shell.SendKeys($keys); Start-Sleep 1
}
$shell = New-Object -ComObject WScript.Shell
Wait-For "Ctrl+W closes the window and ends the app" {
  if (Test-Window $true) { Send-ToApp "^w" }
  (Get-App).Count -eq 0
}
Start-Process $exe
Wait-For "the app opens again" { Test-Window $true }
Start-Sleep 2
Wait-For "Ctrl+Q ends the app" {
  Send-ToApp "^q"
  (Get-App).Count -eq 0
}
