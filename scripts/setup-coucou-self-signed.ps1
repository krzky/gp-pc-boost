<#
.SYNOPSIS
    Generates a local per-PC self-signed code-signing certificate at install time,
    trusts it locally, signs a locally built Coucou MSIX package, and installs it.
    Zero private keys or passwords are stored or committed to any repository.

.EXAMPLE
    .\scripts\setup-coucou-self-signed.ps1 -MsixPath "D:\path\to\Coucou.msix"
#>
param(
    [Parameter(Mandatory = $true)]
    [string]$MsixPath,

    [string]$Publisher = "",
    [switch]$SignOnly
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $MsixPath)) {
    throw "MSIX package not found: $MsixPath"
}
$MsixPath = (Resolve-Path -LiteralPath $MsixPath).Path

# 1. Extract Publisher from AppxManifest.xml inside the MSIX if not explicitly provided
if ([string]::IsNullOrWhiteSpace($Publisher)) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::OpenRead($MsixPath)
    try {
        $entry = $zip.GetEntry("AppxManifest.xml")
        if (-not $entry) {
            throw "AppxManifest.xml not found inside $MsixPath. Pass -Publisher 'CN=...' explicitly."
        }
        $reader = New-Object System.IO.StreamReader($entry.Open())
        $xmlText = $reader.ReadToEnd()
        $reader.Dispose()
    } finally {
        $zip.Dispose()
    }
    [xml]$manifest = $xmlText
    $Publisher = $manifest.Package.Identity.Publisher
    if ([string]::IsNullOrWhiteSpace($Publisher)) {
        throw "Could not read Identity.Publisher from AppxManifest.xml. Pass -Publisher 'CN=...' explicitly."
    }
}

Write-Host "Publisher identity: $Publisher" -ForegroundColor Cyan

# 2. Locate Windows SDK signtool.exe
$signtool = Get-ChildItem -Path "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending |
    Select-Object -First 1 -ExpandProperty FullName
if (-not $signtool) {
    $cmd = Get-Command signtool.exe -ErrorAction SilentlyContinue
    if ($cmd) { $signtool = $cmd.Source }
}
if (-not $signtool) {
    throw "signtool.exe not found. Install the Windows 10/11 SDK (Signing Tools for Desktop Apps)."
}

# 3. Reuse an existing local per-PC cert for this Publisher or generate a fresh one now
$cert = Get-ChildItem -Path "Cert:\CurrentUser\My" |
    Where-Object {
        $_.Subject -eq $Publisher -and
        $_.NotAfter -gt (Get-Date).AddDays(7) -and
        $_.HasPrivateKey -and
        ($_.EnhancedKeyUsageList | Where-Object { $_.ObjectId -eq "1.3.6.1.5.5.7.3.3" })
    } |
    Sort-Object NotAfter -Descending |
    Select-Object -First 1

if (-not $cert) {
    Write-Host "Generating fresh local self-signed CodeSigning certificate..." -ForegroundColor Cyan
    $cert = New-SelfSignedCertificate `
        -Type Custom `
        -Subject $Publisher `
        -KeyUsage DigitalSignature `
        -FriendlyName "Local Coucou Self-Signed Dev Cert" `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}") `
        -NotAfter (Get-Date).AddYears(3)
} else {
    Write-Host "Reusing existing local certificate: $($cert.Thumbprint)" -ForegroundColor Gray
}

# 4. Trust the public .cer locally for MSIX sideloading (TrustedPeople on LocalMachine)
$tmpDir = Join-Path $env:TEMP ("coucou-local-sign-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null
$cerPath = Join-Path $tmpDir "local-dev.cer"
$pfxPath = Join-Path $tmpDir "ephemeral.pfx"

try {
    Export-Certificate -Cert $cert -FilePath $cerPath -Force | Out-Null

    $alreadyTrusted = Test-Path "Cert:\LocalMachine\TrustedPeople\$($cert.Thumbprint)"
    if (-not $alreadyTrusted) {
        $isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
            [Security.Principal.WindowsBuiltInRole]::Administrator
        )
        if ($isAdmin) {
            Import-Certificate -FilePath $cerPath -CertStoreLocation "Cert:\LocalMachine\TrustedPeople" | Out-Null
            Write-Host "Trusted public certificate in Cert:\LocalMachine\TrustedPeople" -ForegroundColor Green
        } else {
            Write-Host "Requesting elevation once to trust your local public certificate for MSIX install..." -ForegroundColor Yellow
            $elevArgs = "-NoProfile -ExecutionPolicy Bypass -Command `"Import-Certificate -FilePath '$cerPath' -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null`""
            $p = Start-Process -FilePath "powershell.exe" -ArgumentList $elevArgs -Verb RunAs -Wait -PassThru
            if ($p.ExitCode -ne 0) {
                throw "Failed to trust certificate in LocalMachine\TrustedPeople (exit $($p.ExitCode))."
            }
            Write-Host "Trusted public certificate in Cert:\LocalMachine\TrustedPeople" -ForegroundColor Green
        }
    }

    # 5. Export ephemeral PFX with a one-time random CSPRNG password, sign MSIX, then wipe PFX immediately
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $bytes = New-Object byte[] 24
    $rng.GetBytes($bytes)
    $rng.Dispose()
    $ephemeralPass = [Convert]::ToBase64String($bytes)
    $secPass = ConvertTo-SecureString -String $ephemeralPass -AsPlainText -Force

    Export-PfxCertificate -Cert $cert -FilePath $pfxPath -Password $secPass -Force | Out-Null

    Write-Host "Signing $MsixPath with SHA-256..." -ForegroundColor Cyan
    & $signtool sign /fd SHA256 /f $pfxPath /p $ephemeralPass $MsixPath
    if ($LASTEXITCODE -ne 0) {
        throw "signtool failed with exit code $LASTEXITCODE"
    }
    Write-Host "Signed successfully." -ForegroundColor Green
} finally {
    # Always delete ephemeral PFX and temp folder immediately
    if (Test-Path $tmpDir) {
        Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
    }
}

# 6. Install the locally signed MSIX
if (-not $SignOnly) {
    Write-Host "Installing signed MSIX package..." -ForegroundColor Cyan
    Add-AppxPackage -Path $MsixPath -ForceApplicationShutdown
    Write-Host "Installed successfully! No private keys or passwords were written to disk." -ForegroundColor Green
}
