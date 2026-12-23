# Installs Sayra silently, checks that it starts and stays up, then uninstalls it.
# Meant for a clean CI machine: it replaces and removes an existing installation.
param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'Refusing to run outside CI: this would remove your own Sayra.' }

$dir = Join-Path $env:LOCALAPPDATA 'Sayra'
$exe = Join-Path $dir 'sayra.exe'

Start-Process (Resolve-Path $Installer) -ArgumentList '/S' -Wait
foreach ($file in 'sayra.exe', 'LICENSE', 'THIRD_PARTY_NOTICES.md') {
  if (-not (Test-Path (Join-Path $dir $file))) { throw "$file was not installed" }
}

$app = Start-Process $exe -PassThru
Start-Sleep -Seconds 20
$app.Refresh()
if ($app.HasExited) { throw "Sayra exited after start with code $($app.ExitCode)" }
$webview = @(Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object CommandLine -Match 'sayra')
if ($webview.Count -eq 0) { throw 'Sayra opened no window' }
Write-Host "Sayra is running with $($webview.Count) WebView processes"
Stop-Process -Id $app.Id -Force
$app.WaitForExit()

Start-Process (Join-Path $dir 'uninstall.exe') -ArgumentList '/S' -Wait
$deadline = (Get-Date).AddSeconds(30)
while ((Test-Path $exe) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
if (Test-Path $exe) { throw 'The uninstaller left sayra.exe behind' }
Write-Host 'Installed, started and uninstalled'
