# What the end to end scripts share: a sandbox folder with a space and an accent in its
# name, the scratch branch of the registry, running programs and asserting.
# The script files stay ASCII: Windows PowerShell would misread an accent written here.
$branch = 'HKCU:\Software\FexariumTest\Sandbox'

function New-Box([string]$name) {
    $id = [Guid]::NewGuid().ToString('N').Substring(0, 8)
    Join-Path ([IO.Path]::GetTempPath()) "fexarium $name prueba $([char]0x00F1) $id"
}

function Remove-Branch {
    if (Test-Path $branch) { Remove-Item -Recurse -Force $branch }
}

# rmdir does not go through junctions; Remove-Item of Windows PowerShell may.
function Remove-Box([string]$box) {
    if (Test-Path $box) { cmd /c rmdir /s /q "$box" }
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

# A program that has to end with a code and, if asked, say something.
function Invoke-Step([string]$file, [string]$arguments, [int]$code = 0, [string]$says = '') {
    $r = Invoke-Program $file $arguments
    Write-Host "> $(Split-Path $file -Leaf) $arguments  [$($r.Code)]"
    ($r.Out + $r.Err).TrimEnd() -split "`r?`n" |
        Where-Object { $_ -and $_ -notlike 'Sandbox:*' } |
        ForEach-Object { Write-Host "    $_" }
    if ($r.Code -ne $code) { throw "expected code $code" }
    if ($says -and -not ($r.Out + $r.Err).Contains($says)) { throw "expected it to say: $says" }
    $r
}

# Every file and folder below a sandbox but the log, the saved catalog and the lock.
function Get-Tree([string]$box) {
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
