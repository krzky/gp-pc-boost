<#
.SYNOPSIS
    Syncs local wiki/*.md pages directly to the GitHub Wiki repository
    (https://github.com/krzky/gp-pc-boost.wiki.git).
    Note: GitHub requires creating & saving the first Wiki page once via the web UI
    (https://github.com/krzky/gp-pc-boost/wiki) before the .wiki.git repo is provisioned.
#>
param(
    [string]$WikiRemote = "https://github.com/krzky/gp-pc-boost.wiki.git"
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$srcWiki = Join-Path $repoRoot "wiki"
if (-not (Test-Path $srcWiki)) {
    throw "wiki directory not found at $srcWiki"
}

$tmp = Join-Path $env:TEMP ("gp-pc-boost-wiki-sync-" + [Guid]::NewGuid().ToString("N"))
try {
    Write-Host "Cloning $WikiRemote..." -ForegroundColor Cyan
    git clone $WikiRemote $tmp
    if ($LASTEXITCODE -ne 0) {
        throw "Wiki git repo is not initialized yet. Open https://github.com/krzky/gp-pc-boost/wiki, click 'Create the first page' -> 'Save Page' once, then re-run this script."
    }
    Copy-Item (Join-Path $srcWiki "*.md") $tmp -Force
    Push-Location $tmp
    try {
        git add -A
        $status = git status --porcelain
        if ([string]::IsNullOrWhiteSpace($status)) {
            Write-Host "GitHub Wiki is already up to date." -ForegroundColor Green
            return
        }
        git commit -m "Sync Wiki pages from main repository"
        if ($LASTEXITCODE -ne 0) { throw "git commit failed" }
        git push origin HEAD
        if ($LASTEXITCODE -ne 0) { throw "git push failed" }
        Write-Host "GitHub Wiki updated successfully!" -ForegroundColor Green
    } finally {
        Pop-Location
    }
} finally {
    if (Test-Path $tmp) {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}
