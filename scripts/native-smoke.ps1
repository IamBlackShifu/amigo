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
$appProcess = $null
try {
    $appProcess = Start-Process -FilePath $executable -PassThru -WindowStyle Hidden
    $env:AMIGO_SMOKE_PID = [string]$appProcess.Id
    node scripts/native-smoke.mjs
    if ($LASTEXITCODE -ne 0) { throw 'Native smoke test failed.' }
} finally {
    $env:AMIGO_SMOKE_PID = $previousSmokePid
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $previousArguments
    if ($appProcess -and !$appProcess.HasExited) {
        $null = $appProcess.CloseMainWindow()
        if (!$appProcess.WaitForExit(5000)) { Stop-Process -Id $appProcess.Id }
    }
}
