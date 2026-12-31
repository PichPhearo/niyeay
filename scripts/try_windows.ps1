# Installs Niyeay without questions, starts it and removes it again. Only for the
# computers of GitHub: it would replace the Niyeay that is installed here.
param([Parameter(Mandatory)][string]$Setup, [Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Only run this on GitHub.' }

$folder = Join-Path $env:LOCALAPPDATA 'Niyeay'
$program = Join-Path $folder 'Niyeay.exe'
$words = Join-Path $env:APPDATA 'io.github.pichphearo.niyeay\niyeay.sqlite'

$install = Start-Process $Setup '/S' -Wait -PassThru
if ($install.ExitCode -ne 0) { throw "The setup file ended with $($install.ExitCode)." }
$found = (Get-Item $program).VersionInfo.ProductVersion
if ($found -ne $Version) { throw "It installed version $found." }

$app = Start-Process $program -PassThru
for ($i = 0; $i -lt 30 -and -not (Test-Path $words); $i++) { Start-Sleep 1 }
Start-Sleep 5
if ($app.HasExited) { throw "Niyeay closed by itself with $($app.ExitCode)." }
if (-not (Test-Path $words)) { throw 'Niyeay did not start completely.' }
Stop-Process $app -Force
Start-Sleep 2

Start-Process (Join-Path $folder 'uninstall.exe') '/S' -Wait
for ($i = 0; $i -lt 30 -and (Test-Path $program); $i++) { Start-Sleep 1 }
if (Test-Path $program) { throw 'Niyeay is still there after removing it.' }
"Niyeay $Version can be installed, started and removed."
