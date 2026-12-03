# Installs Fexarium for the current user, without administrator:
#   irm https://raw.githubusercontent.com/israelazt/fexarium/main/install.ps1 | iex
# It downloads the latest release, checks its sha256 and runs `fexarium self install`.
# The file stays ASCII: Windows PowerShell would misread an accent written here.
param(
    [string]$Zip,      # tests: a local zip, with its .sha256 beside, instead of downloading
    [string]$Sandbox   # tests: keep everything inside this folder (FEXARIUM_SANDBOX)
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repository = 'israelazt/fexarium'
[Net.ServicePointManager]::SecurityProtocol =
    [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$work = Join-Path $env:TEMP ('fexarium-install-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $work | Out-Null
$before = $env:FEXARIUM_SANDBOX
try {
    if (-not $Zip) {
        $request = [Net.HttpWebRequest]::Create("https://github.com/$repository/releases/latest")
        $request.AllowAutoRedirect = $false
        $response = $request.GetResponse()
        $location = $response.Headers['Location']
        $response.Close()
        if ($location -notmatch '/releases/tag/v(\d+\.\d+\.\d+)$') {
            throw "$repository no tiene releases publicadas"
        }
        $name = "fexarium-$($Matches[1])-windows-x86_64.zip"
        $url = "https://github.com/$repository/releases/download/v$($Matches[1])/$name"
        $Zip = Join-Path $work $name
        Invoke-WebRequest $url -OutFile $Zip -UseBasicParsing
        Invoke-WebRequest "$url.sha256" -OutFile "$Zip.sha256" -UseBasicParsing
    }
    $expected = ((Get-Content -LiteralPath "$Zip.sha256" -Raw) -split '\s+')[0]
    if ((Get-FileHash -LiteralPath $Zip -Algorithm SHA256).Hash -ne $expected) {
        throw 'el sha256 no coincide: no se instala nada'
    }
    $package = Join-Path $work 'package'
    Expand-Archive -LiteralPath $Zip -DestinationPath $package
    if ($Sandbox) { $env:FEXARIUM_SANDBOX = $Sandbox }
    & (Join-Path $package 'fexarium.exe') self install
    if ($LASTEXITCODE -ne 0) { throw "fexarium self install fallo (codigo $LASTEXITCODE)" }
} finally {
    $env:FEXARIUM_SANDBOX = $before
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
Write-Host 'Abre una terminal nueva y escribe fexarium'
