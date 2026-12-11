# Runs the same checks as GitHub CI, on your own machine (Windows PowerShell).
# From the repository root:   powershell -ExecutionPolicy Bypass -File tools\check-all.ps1
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$failed = @()

function Run-Step([string]$name, [string]$dir, [string]$exe, [string[]]$arguments) {
    Write-Host "`n=== $name ===" -ForegroundColor Cyan
    Push-Location (Join-Path $root $dir)
    & $exe @arguments
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { $script:failed += $name; Write-Host "FAILED: $name" -ForegroundColor Red }
    else { Write-Host "OK: $name" -ForegroundColor Green }
}

Write-Host "=== layout ===" -ForegroundColor Cyan
$required = @(".github/workflows/ci.yml", ".github/workflows/pages.yml", "src/rust/Cargo.toml",
              "src/python/pyproject.toml", "site/package.json", "docs/README.md", "README.md")
foreach ($f in $required) {
    if (-not (Test-Path $f)) { Write-Host "MISSING: $f" -ForegroundColor Red; $failed += "missing $f" }
}
if (Test-Path ".git") {
    $fmt = git rev-parse --show-object-format
    if ($fmt -ne "sha1") {
        Write-Host "WARNING: this repository uses '$fmt'. GitHub needs sha1. See docs/troubleshooting.md" -ForegroundColor Yellow
        $failed += "git object format is $fmt"
    }
}

Run-Step "rust: format (fixes files)" "src/rust" "cargo" @("fmt")
Run-Step "rust: clippy"              "src/rust" "cargo" @("clippy", "--workspace", "--all-targets", "--", "-D", "warnings")
Run-Step "rust: tests"               "src/rust" "cargo" @("test", "--workspace")
Run-Step "python: install"           "src/python" "uv" @("sync", "--locked")
Run-Step "python: ruff"              "src/python" "uv" @("run", "ruff", "check", ".")
Run-Step "python: tests"             "src/python" "uv" @("run", "pytest")
Run-Step "site: install"             "site" "npm" @("ci")
Run-Step "site: build"               "site" "npm" @("run", "build")

Write-Host ""
if ($failed.Count -eq 0) { Write-Host "ALL CHECKS PASSED. Safe to push." -ForegroundColor Green }
else { Write-Host "FAILED: $($failed -join ', ')" -ForegroundColor Red; Write-Host "Send the red output above to get a fix." }
