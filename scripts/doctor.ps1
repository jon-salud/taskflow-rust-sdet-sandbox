$ErrorActionPreference = "Stop"
$RequiredFailed = $false

Write-Host "TaskFlow Rust SDET Sandbox Doctor (Windows PowerShell)"
Write-Host "-------------------------------------------------------"

function Test-RequiredTool {
    param([string]$Label, [string]$Exe, [string[]]$ToolArgs)
    try {
        $out = & $Exe @ToolArgs 2>$null
        if ($LASTEXITCODE -eq 0 -and $out) {
            $first = ($out | Select-Object -First 1).ToString().Trim()
            Write-Host ("[PASS] {0,-26} {1}" -f $Label, $first)
            return
        }
    } catch {}
    Write-Host ("[FAIL] {0,-26} missing required tool" -f $Label)
    $script:RequiredFailed = $true
}

function Test-OptionalTool {
    param([string]$Label, [string]$Exe, [string[]]$ToolArgs)
    try {
        $out = & $Exe @ToolArgs 2>$null
        if ($LASTEXITCODE -eq 0 -and $out) {
            $first = ($out | Select-Object -First 1).ToString().Trim()
            Write-Host ("[OK]   {0,-26} {1}" -f $Label, $first)
            return
        }
    } catch {}
    Write-Host ("[WARN] {0,-26} not installed (optional for core labs)" -f $Label)
}

Test-RequiredTool "rustc" "rustc" @("--version")
Test-RequiredTool "cargo" "cargo" @("--version")
Test-RequiredTool "clippy" "cargo" @("clippy", "--version")
Test-RequiredTool "rustfmt" "cargo" @("fmt", "--version")
Test-RequiredTool "git" "git" @("--version")

Test-OptionalTool "cargo-nextest (optional)" "cargo" @("nextest", "--version")
Test-OptionalTool "cargo-insta (optional)" "cargo" @("insta", "--version")
Test-OptionalTool "cargo-audit (optional)" "cargo" @("audit", "--version")
Test-OptionalTool "cargo-deny (optional)" "cargo" @("deny", "--version")
Test-OptionalTool "cargo-llvm-cov (optional)" "cargo" @("llvm-cov", "--version")

$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $CargoBin) -and ($env:PATH -notlike "*$CargoBin*")) {
    Write-Host "[WARN] $CargoBin exists on disk but is missing from PATH."
}

if ($RequiredFailed) {
    Write-Error "Doctor failed: install Rust (rustup-init.exe + MSVC Build Tools) and Git, or switch to GitHub Codespaces."
    exit 1
}

Write-Host "`nDoctor passed: required Rust toolchain ready."
