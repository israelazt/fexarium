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
# The same rule as the program: Spanish for a Spanish Windows, English for the rest.
$spanish = (Get-Culture).Name -like 'es*'
function Say([string]$es, [string]$en) { if ($spanish) { $es } else { $en } }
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
            throw (Say "$repository no tiene versiones publicadas" "$repository has no published releases")
        }
        $name = "fexarium-$($Matches[1])-windows-x86_64.zip"
        $url = "https://github.com/$repository/releases/download/v$($Matches[1])/$name"
        $Zip = Join-Path $work $name
        Invoke-WebRequest $url -OutFile $Zip -UseBasicParsing
        Invoke-WebRequest "$url.sha256" -OutFile "$Zip.sha256" -UseBasicParsing
    }
    $expected = ((Get-Content -LiteralPath "$Zip.sha256" -Raw) -split '\s+')[0]
    if ((Get-FileHash -LiteralPath $Zip -Algorithm SHA256).Hash -ne $expected) {
        throw (Say 'el sha256 no coincide: no se instala nada' 'the sha256 does not match: nothing is installed')
    }
    $package = Join-Path $work 'package'
    Expand-Archive -LiteralPath $Zip -DestinationPath $package
    if ($Sandbox) { $env:FEXARIUM_SANDBOX = $Sandbox }
    & (Join-Path $package 'fexarium.exe') self install
    if ($LASTEXITCODE -ne 0) {
        throw (Say "fexarium self install fallo (codigo $LASTEXITCODE)" "fexarium self install failed (code $LASTEXITCODE)")
    }
} finally {
    $env:FEXARIUM_SANDBOX = $before
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
Write-Host (Say 'Abre una terminal nueva y escribe fexarium' 'Open a new terminal and type fexarium')
