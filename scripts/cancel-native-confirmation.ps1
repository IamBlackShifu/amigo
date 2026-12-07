param([Parameter(Mandatory = $true)][int]$AppProcessId, [ValidateSet("Deny", "Cancel")][string]$Action = "Cancel")
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$condition = [Windows.Automation.AndCondition]::new(
    [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ProcessIdProperty, $AppProcessId),
    [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, 'AMIGO · Confirm cloud request')
)
$deadline = [DateTime]::UtcNow.AddSeconds(20)
$dialog = $null
while ([DateTime]::UtcNow -lt $deadline) {
    $dialog = [Windows.Automation.AutomationElement]::RootElement.FindFirst([Windows.Automation.TreeScope]::Children, $condition)
    if ($dialog) { break }
    Start-Sleep -Milliseconds 100
}
if (!$dialog) { throw 'Native confirmation dialog was not found for the test process.' }
Start-Sleep -Milliseconds 500
$texts = $dialog.FindAll([Windows.Automation.TreeScope]::Descendants,
    [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Text))
$display = ($texts | ForEach-Object { $_.Current.Name }) -join "`n"
$valid = $display.Contains('api.openai.com') -and $display.Contains('synthetic-model') -and $display.Contains('Synthetic native confirmation\nline two')
$cancel = $dialog.FindFirst([Windows.Automation.TreeScope]::Descendants,
    [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, $Action))
if (!$cancel -or $cancel.Current.ProcessId -ne $AppProcessId) { throw 'Test-owned Cancel control missing.' }
# This dialog implementation exposes Win32 Button controls as UIA panes.
if ($cancel.Current.ClassName -ne 'CCPushButton' -or !$cancel.Current.NativeWindowHandle) {
    throw ('Unexpected Cancel control class: ' + $cancel.Current.ClassName)
}
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class AmigoCancelControl {
    [DllImport("user32.dll", CharSet = CharSet.Auto)]
    public static extern IntPtr SendMessage(IntPtr hwnd, uint message, IntPtr wparam, IntPtr lparam);
}
"@
# rfd 0.16.1: custom Yes/Deny=1004, Cancel=1001. Never invoke custom No/Send=1008.
$lock = Get-Content -LiteralPath (Join-Path $PSScriptRoot '../apps/desktop/src-tauri/Cargo.lock') -Raw
if ($lock -notmatch 'name = "rfd"\s+version = "0\.16\.1"') { throw 'Revalidate the native Cancel ID after changing rfd.' }
$buttonId = if ($Action -eq "Deny") { 1004 } else { 1001 }
$null = [AmigoCancelControl]::SendMessage([IntPtr]$dialog.Current.NativeWindowHandle, 1126, [IntPtr]$buttonId, [IntPtr]::Zero)
if (!$valid) { throw 'Native confirmation did not display the expected synthetic payload and destination.' }
Write-Output "PASS: native confirmation contents checked and $Action invoked."
