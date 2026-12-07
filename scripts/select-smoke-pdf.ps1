param(
    [Parameter(Mandatory = $true)][int]$AppProcessId,
    [Parameter(Mandatory = $true)][string]$Fixture
)
$ErrorActionPreference = 'Stop'
$item = Get-Item -LiteralPath $Fixture
if ($item.PSIsContainer -or $item.Name -notmatch '^amigo-smoke-[a-f0-9]{32}\.pdf$') {
    throw 'Expected the generated synthetic PDF fixture.'
}
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$condition = [Windows.Automation.AndCondition]::new(
    [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ProcessIdProperty, $AppProcessId),
    [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, 'Choose a text or PDF file')
)
$deadline = [DateTime]::UtcNow.AddSeconds(15)
$processCondition = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ProcessIdProperty, $AppProcessId)
$root = [Windows.Automation.AutomationElement]::RootElement
do {
    $dialog = $root.FindFirst([Windows.Automation.TreeScope]::Children, $condition)
    if (!$dialog) {
        foreach ($ownedWindow in $root.FindAll([Windows.Automation.TreeScope]::Children, $processCondition)) {
            $dialog = $ownedWindow.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
            if ($dialog) { break }
        }
    }
    if (!$dialog) { Start-Sleep -Milliseconds 100 }
} until ($dialog -or [DateTime]::UtcNow -ge $deadline)
if (!$dialog) {
    $windows = $root.FindAll([Windows.Automation.TreeScope]::Children, $processCondition)
    $names = ($windows | ForEach-Object { $_.Current.Name + ' [' + $_.Current.ClassName + ']' }) -join ', '
    throw "The PDF picker did not appear for the test process. Windows: $names"
}
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class AmigoPickerControl {
    [DllImport("user32.dll")]
    public static extern IntPtr GetDlgItem(IntPtr dialog, int id);
    [DllImport("user32.dll", EntryPoint = "SendMessageW")]
    public static extern IntPtr Send(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll", EntryPoint = "SendMessageW", CharSet = CharSet.Unicode)]
    public static extern IntPtr SetText(IntPtr window, uint message, IntPtr wParam, string value);
    [DllImport("user32.dll", EntryPoint = "PostMessageW")]
    public static extern bool Post(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
}
"@
$handle = [IntPtr]$dialog.Current.NativeWindowHandle
if ($handle -eq [IntPtr]::Zero -or $dialog.Current.ProcessId -ne $AppProcessId -or $dialog.Current.ClassName -ne '#32770') {
    throw 'Expected the Win32 file picker owned by the test process.'
}
# Common Item Dialog filename combo and Open control.
$combo = [AmigoPickerControl]::GetDlgItem($handle, 1148)
$open = [AmigoPickerControl]::GetDlgItem($handle, 1)
if ($combo -eq [IntPtr]::Zero -or $open -eq [IntPtr]::Zero) {
    throw 'Expected filename and Open controls in the test picker.'
}
$edit = [AmigoPickerControl]::Send($combo, 1031, [IntPtr]::Zero, [IntPtr]::Zero)
if ($edit -eq [IntPtr]::Zero) { throw 'Expected the filename edit control.' }
if ([AmigoPickerControl]::SetText($edit, 12, [IntPtr]::Zero, $item.FullName) -eq [IntPtr]::Zero) {
    throw 'Could not set the synthetic fixture path.'
}
if (![AmigoPickerControl]::Post($handle, 273, [IntPtr]1, $open)) { throw 'Could not select the test fixture.' }
