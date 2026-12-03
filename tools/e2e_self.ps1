# Fexarium installing and removing itself with install.ps1 and a local package, inside a
# sandbox whose PATH starts as "a;b". It stops at the first failure and cleans up.
# Usage: powershell -File tools/e2e_self.ps1 [-Keep]
param([switch]$Keep)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
Set-Location $repo
. (Join-Path $PSScriptRoot 'e2e_lib.ps1')

powershell -NoProfile -File tools/package.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$manifest = Get-Content fexarium.json -Raw -Encoding UTF8 | ConvertFrom-Json
$version = $manifest.version
$zip = Join-Path $repo "dist\$($manifest.targets.'windows-x86_64'.asset.Replace('{version}', $version))"

$box = New-Box 'self'
$inside = Join-Path $box 'sandbox'
$root = Join-Path $inside 'root'

function Get-SandboxPath {
    $key = Get-Item $branch
    "$($key.GetValueKind('Path'))|$($key.GetValue('Path', $null, 'DoNotExpandEnvironmentNames'))"
}

Remove-Branch
New-Item -Path $branch -Force | Out-Null
New-ItemProperty -Path $branch -Name Path -Value 'a;b' -PropertyType ExpandString | Out-Null
$pathBefore = Get-SandboxPath
try {
    New-Item -ItemType Directory -Force $box | Out-Null
    # Spanish for the program whatever the machine; install.ps1 follows Windows.
    New-Item -ItemType Directory -Force (Join-Path $root 'cli') | Out-Null
    Set-Content (Join-Path $root 'cli\settings.json') '{"schema":1,"language":"es"}' -Encoding ascii
    $opens = if ((Get-Culture).Name -like 'es*') { 'Abre una terminal nueva y escribe' } else { 'Open a new terminal and type' }
    $installer = Join-Path $repo 'install.ps1'
    $arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$installer`" -Zip `"$zip`" -Sandbox `"$inside`""
    $null = Invoke-Step 'powershell.exe' $arguments 0 $opens
    Assert (Test-Path (Join-Path $root 'apps\fexarium\current')) 'the junction current is there'
    $shim = Join-Path $root 'bin\fexarium.exe'
    Assert (Test-Path $shim) 'the shim is there'
    Assert ((Get-SandboxPath) -ceq "$pathBefore;$(Join-Path $root 'bin')") "the PATH has our folder: $(Get-SandboxPath)"
    $r = Invoke-Step $shim '--version'
    Assert ($r.Out.Trim() -ceq "fexarium $version") 'the shim answers'

    $env:FEXARIUM_SANDBOX = $inside
    $package = Join-Path $box 'package'
    Expand-Archive -LiteralPath $zip -DestinationPath $package
    $tree = Get-Tree $inside
    $path = Get-SandboxPath
    $null = Invoke-Step (Join-Path $package 'fexarium.exe') 'self install' 0 'ya est'
    Assert ((Get-Tree $inside) -ceq $tree -and (Get-SandboxPath) -ceq $path) 'a second self install changes nothing'

    $null = Invoke-Step $shim 'self uninstall' 0 'desinstalado'
    Assert ((Get-SandboxPath) -ceq $pathBefore) "the PATH is as before: $(Get-SandboxPath)"
    Assert (-not (Test-Path $root)) 'the root is gone'
    $files = @(Get-ChildItem $inside -Recurse -Force -File)
    $stray = @($files | Where-Object { $_.FullName -notlike '*\temp\fexarium-removed-*' })
    Assert ($files.Count -gt 0 -and $stray.Count -eq 0) "only the programs that ran are left: $($files.Name -join ', ')"
    Write-Host 'self install and uninstall: ok'
} finally {
    Remove-Item Env:FEXARIUM_SANDBOX -ErrorAction SilentlyContinue
    Remove-Branch
    if (-not $Keep) { Remove-Box $box }
}
