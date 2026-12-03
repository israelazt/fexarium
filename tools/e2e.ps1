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

# The script file stays ASCII: Windows PowerShell would misread an accent written here.
$id = [Guid]::NewGuid().ToString('N').Substring(0, 8)
$box = Join-Path ([IO.Path]::GetTempPath()) "fexarium e2e prueba $([char]0x00F1) $id"
$branch = 'HKCU:\Software\FexariumTest\Sandbox'

function Remove-Branch {
    if (Test-Path $branch) { Remove-Item -Recurse -Force $branch }
}

# Runs a program and returns its code and what it wrote, read as UTF-8.
function Invoke-Program([string]$file, [string]$arguments) {
    $info = New-Object Diagnostics.ProcessStartInfo $file, $arguments
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.StandardOutputEncoding = [Text.Encoding]::UTF8
    $info.StandardErrorEncoding = [Text.Encoding]::UTF8
    $process = [Diagnostics.Process]::Start($info)
    $errors = $process.StandardError.ReadToEndAsync()
    $out = $process.StandardOutput.ReadToEnd()
    $process.WaitForExit()
    New-Object PSObject -Property @{ Code = $process.ExitCode; Out = $out; Err = $errors.Result }
}

# An order that has to end with a code and, if asked, say something.
function Step([string]$arguments, [int]$code = 0, [string]$says = '') {
    $r = Invoke-Program $fexarium $arguments
    Write-Host "> fexarium $arguments  [$($r.Code)]"
    ($r.Out + $r.Err).TrimEnd() -split "`r?`n" |
        Where-Object { $_ -and $_ -notlike 'Sandbox:*' } |
        ForEach-Object { Write-Host "    $_" }
    if ($r.Code -ne $code) { throw "expected code $code" }
    if ($says -and -not ($r.Out + $r.Err).Contains($says)) { throw "expected it to say: $says" }
    $r
}

# Every file and folder of the sandbox but the log and the saved catalog.
function Get-Tree {
    if (-not (Test-Path $box)) { return '' }
    (Get-ChildItem $box -Recurse -Force |
        Where-Object { $_.Name -notin 'fexarium.log', 'catalog.json', 'lock' } |
        ForEach-Object { "$($_.FullName.Substring($box.Length)) $($_.Length)" } |
        Sort-Object) -join "`n"
}

function Assert([bool]$holds, [string]$what) {
    if (-not $holds) { throw "failed: $what" }
    Write-Host "  ok  $what"
}

Remove-Branch
$env:FEXARIUM_SANDBOX = $box
try {
    Write-Host "sandbox: $box"
    $null = Step 'search spectrifex' 0 'spectrifex'
    $null = Step 'info spectrifex' 0 '0.0.1'

    $before = Get-Tree
    $null = Step 'install spectrifex --dry-run' 0 'spectrifex'
    Assert ((Get-Tree) -ceq $before) 'a dry run changes nothing'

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

    $before = Get-Tree
    $null = Step 'install israelazt/purifex' 1 '--yes'
    $null = Step 'install israelazt/purifex --yes' 1 'no tiene versiones publicadas'
    Assert ((Get-Tree) -ceq $before) 'nothing changed'

    $null = Step 'install israelazt/spectrifex@0.0.1' 0 'instalada'
    $null = Step 'uninstall spectrifex' 0 'desinstalada'
    Write-Host 'step 9 (open the app and uninstall it with --close): not run, it opens a window'
    Write-Host 'end to end: ok'
} finally {
    Remove-Item Env:FEXARIUM_SANDBOX
    Remove-Branch
    # rmdir does not go through junctions; Remove-Item of Windows PowerShell may.
    if (-not $Keep -and (Test-Path $box)) { cmd /c rmdir /s /q "$box" }
}
