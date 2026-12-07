param([switch]$Pdf)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$executable = Join-Path (Get-Location) 'apps/desktop/src-tauri/target/debug/amigo-desktop.exe'
if (!(Test-Path -LiteralPath $executable)) { throw 'Build native app with tauri/custom-protocol first.' }
$probe = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 12982)
$probe.Start()
$probe.Stop()
$previousArguments = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=12982 --remote-debugging-address=127.0.0.1'
$previousSmokePid = $env:AMIGO_SMOKE_PID
$previousFact = $env:AMIGO_SMOKE_FACT
$previousPdf = $env:AMIGO_SMOKE_PDF
$fixture = $null
$env:AMIGO_SMOKE_FACT = "Synthetic memory $([guid]::NewGuid())"
try {
    $env:AMIGO_SMOKE_PDF = $null
    if ($Pdf) {
        $fixtureName = 'amigo-smoke-' + [Guid]::NewGuid().ToString('N') + '.pdf'
        $fixture = Join-Path (Get-Location) ".local/$fixtureName"
        $null = New-Item -ItemType Directory -Path '.local' -Force
        & ./.venv/Scripts/python.exe -c 'import sys; from pathlib import Path; sys.path[:0] = [''services/intelligence/tests'', ''services/intelligence'']; from test_pdf import make_pdf; Path(sys.argv[1]).write_bytes(make_pdf(2, text=True))' $fixture
        if ($LASTEXITCODE -ne 0) { throw 'Could not generate synthetic PDF fixture.' }
        $originalHash = (Get-FileHash -LiteralPath $fixture).Hash
        $env:AMIGO_SMOKE_PDF = $fixture
    }
    foreach ($phase in @('--exercise', '--recall')) {
        $appProcess = Start-Process -FilePath $executable -PassThru -WindowStyle Hidden
        try {
            $env:AMIGO_SMOKE_PID = [string]$appProcess.Id
            node scripts/native-smoke.mjs $phase
            if ($LASTEXITCODE -ne 0) { throw 'Native smoke test failed.' }
        } finally {
            if (!$appProcess.HasExited) {
                $null = $appProcess.CloseMainWindow()
                if (!$appProcess.WaitForExit(5000)) { Stop-Process -Id $appProcess.Id }
            }
        }
    }
    if ($Pdf) {
        if ((Get-FileHash -LiteralPath $fixture).Hash -ne $originalHash) {
            throw 'Managed copy deletion changed the original fixture.'
        }
        Write-Output 'PASS: the original PDF remained intact.'
    }
} finally {
    if ($fixture) {
        $library = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'com.iloc.amigo.dev/development-text-library'
        if (Test-Path -LiteralPath $library -PathType Container) {
            $pattern = '^[a-f0-9]{32}_' + [Regex]::Escape($fixtureName) + '$'
            Get-ChildItem -LiteralPath $library -File | Where-Object { $_.Name -cmatch $pattern } |
                ForEach-Object { Remove-Item -LiteralPath $_.FullName }
        }
        if (Test-Path -LiteralPath $fixture -PathType Leaf) { Remove-Item -LiteralPath $fixture }
    }
    $env:AMIGO_SMOKE_PDF = $previousPdf
    $env:AMIGO_SMOKE_FACT = $previousFact
    $env:AMIGO_SMOKE_PID = $previousSmokePid
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $previousArguments
}
