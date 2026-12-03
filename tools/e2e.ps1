# End to end against the real GitHub, inside a sandbox (FEXARIUM_SANDBOX): a folder of
# its own in the temporary one, with a space and an accent in its name, and a scratch
# branch of the registry. It stops at the first failure and cleans up either way.
# Purging sends one folder of the sandbox to the Recycle Bin.
# Usage: powershell -File tools/e2e.ps1 [-Keep]
#   -Keep  leaves the sandbox folder to look at it
param([switch]$Keep)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
Set-Location $repo

cargo build --release -p fexarium -p fexarium-shim
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$fexarium = Join-Path $repo 'target\release\fexarium.exe'

. (Join-Path $PSScriptRoot 'e2e_lib.ps1')
$box = New-Box 'e2e'

function Step([string]$arguments, [int]$code = 0, [string]$says = '') {
    Invoke-Step $fexarium $arguments $code $says
}

Remove-Branch
$env:FEXARIUM_SANDBOX = $box
try {
    Write-Host "sandbox: $box"
    $null = Step 'language es' 0 'Idioma'
    $null = Step 'search spectrifex' 0 'spectrifex'
    $null = Step 'info spectrifex' 0 '0.0.1'

    $before = Get-Tree $box
    $null = Step 'install spectrifex --dry-run' 0 'spectrifex'
    Assert ((Get-Tree $box) -ceq $before) 'a dry run changes nothing'

    $watch = [Diagnostics.Stopwatch]::StartNew()
    $null = Step 'install spectrifex@0.0.1' 0 'instalada'
    Write-Host ("  installed in {0:N1} s" -f $watch.Elapsed.TotalSeconds)
    $list = (Step 'list --json').Out | ConvertFrom-Json
    Assert ($list.apps[0].id -eq 'spectrifex' -and $list.apps[0].version -eq '0.0.1') 'list shows it'
    $shim = Invoke-Program (Join-Path $box 'root\bin\spectrifex.exe') '--version'
    Assert ($shim.Out.Trim() -ceq 'spectrifex 0.0.1') "the shim answers: $($shim.Out.Trim())"
    $lnk = Join-Path $box 'start\Fexarium\Spectrifex.lnk'
    Assert (Test-Path $lnk) 'the shortcut is there'
    $target = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk).TargetPath
    Assert ($target.EndsWith('\root\apps\spectrifex\current\spectrifex.exe')) 'it leads through current'

    $null = Step 'doctor' 0 'Todo est'
    Remove-Item (Join-Path $box 'root\bin\spectrifex.shim')
    $null = Step 'doctor' 1 'spectrifex'
    $null = Step 'doctor --fix' 0 'arreglado'
    $null = Step 'doctor' 0 'Todo est'

    $null = Step 'install spectrifex' 1 'ya est'

    $data = Join-Path $box 'root\Spectrifex'
    New-Item -ItemType Directory -Force $data | Out-Null
    Set-Content (Join-Path $data 'settings.json') '{}' -Encoding ascii
    $null = Step 'uninstall spectrifex --purge' 0 'desinstalada'
    Assert (-not (Test-Path $data)) 'its data folder is gone'
    $bin = (New-Object -ComObject Shell.Application).Namespace(10)
    $recycled = @($bin.Items() | Where-Object {
            $_.Name -eq 'Spectrifex' -and
            $_.ExtendedProperty('System.Recycle.DeletedFrom') -eq (Join-Path $box 'root') })
    Assert ($recycled.Count -eq 1) 'and it is in the Recycle Bin'
    $left = @(Get-ChildItem $box -Recurse -Force -File |
            Where-Object { -not $_.FullName.StartsWith((Join-Path $box 'root\cli\')) })
    Assert ($left.Count -eq 0) 'no file is left outside root\cli'
    Assert (-not (Test-Path (Join-Path $box 'root\apps\spectrifex'))) 'nor the folder of the app'

    $before = Get-Tree $box
    $null = Step 'install israelazt/purifex' 1 '--yes'
    $null = Step 'install israelazt/purifex --yes' 1 'no tiene versiones publicadas'
    Assert ((Get-Tree $box) -ceq $before) 'nothing changed'

    $null = Step 'install israelazt/spectrifex@0.0.1' 0 'instalada'
    $null = Step 'uninstall spectrifex' 0 'desinstalada'
    $null = Step 'language en' 0 'Language: English'
    $null = Step 'list' 0 'No apps are installed'
    $null = Step 'install spectrifex@0.0.1' 0 'installed'
    Remove-Item (Join-Path $box 'root\apps\spectrifex\0.0.1\spectrifex.exe')
    $lost = Invoke-Program (Join-Path $box 'root\bin\spectrifex.exe') '--version'
    Assert ($lost.Code -eq 1 -and $lost.Err.Contains('cannot find')) "the shim fails in English: $($lost.Err.Trim())"
    $null = Step 'uninstall spectrifex' 0 'uninstalled'
    $null = Step 'language auto' 0 '('
    Write-Host 'step 9 (open the app and uninstall it with --close): not run, it opens a window'
    Write-Host 'end to end: ok'
} finally {
    Remove-Item Env:FEXARIUM_SANDBOX
    Remove-Branch
    if (-not $Keep) { Remove-Box $box }
}
