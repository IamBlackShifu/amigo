$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
function Check([string]$label, [scriptblock]$command) {
    Write-Host $label
    & $command
    if ($LASTEXITCODE -ne 0) { throw "$label failed with exit $LASTEXITCODE" }
}
Check 'TypeScript' { npm.cmd run typecheck }
Check 'Contract and demo tests' { npm.cmd test }
Check 'Web build' { npm.cmd run build }
Check 'Rust formatting' { cargo +1.92.0 fmt --all -- --check }
Check 'Rust lint' { cargo +1.92.0 clippy --workspace --locked -- -D warnings }
Check 'Rust tests' { cargo +1.92.0 test --workspace --locked }
$env:PYTHONPATH = Join-Path (Get-Location) 'services/intelligence'
Check 'Python lint' { ./.venv/Scripts/python.exe -m ruff check services/intelligence }
Check 'Python formatting' { ./.venv/Scripts/python.exe -m ruff format --check services/intelligence }
Check 'Python types' { ./node_modules/.bin/pyright.cmd --project services/intelligence --pythonpath .venv/Scripts/python.exe }
Check 'Python tests' { ./.venv/Scripts/python.exe -m unittest discover -s services/intelligence/tests -v }
Check 'Desktop preview tests' { npm.cmd run test:ui }
