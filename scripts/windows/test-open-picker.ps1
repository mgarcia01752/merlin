#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
# Drive the real Qt window and its isolated Common Item Dialog on a disposable desktop.
# Run with desktop Windows PowerShell, which supplies the UI Automation assemblies.
param(
    [Parameter(Mandatory)][string]$Launcher,
    [Parameter(Mandatory)][string]$Examples,
    [Parameter(Mandatory)][string]$Evidence
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$Descendants = [Windows.Automation.TreeScope]::Descendants
$Shell = New-Object -ComObject WScript.Shell
$DeadlineSeconds = 30
$PollMilliseconds = 200
$CloseTimeoutMilliseconds = 5000
$Examples = (Resolve-Path -LiteralPath $Examples).Path
$Scratch = New-Item -ItemType Directory -Path (Join-Path $Evidence ([guid]::NewGuid().ToString()))
$Saved = Join-Path $Scratch.FullName 'saved.merlin.json'
$Relative = 'downstream\single\workbench.merlin.json'
$Original = Join-Path $Examples $Relative
$OriginalHash = (Get-FileHash -LiteralPath $Original).Hash
"Launcher: $Launcher; launch directory: $($Scratch.FullName)" |
    Out-File -Encoding utf8 (Join-Path $Scratch.FullName 'picker.txt')

# Reacquire UI Automation elements while the native window is being constructed.
function Wait-For([string]$Description, [scriptblock]$Find) {
    $Timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        try {
            $Result = & $Find
            if ($Result) { return $Result }
        } catch [Windows.Automation.ElementNotAvailableException] {}
        Start-Sleep -Milliseconds $PollMilliseconds
    } while ($Timer.Elapsed.TotalSeconds -lt $DeadlineSeconds)
    throw "Timed out waiting for $Description"
}

function Find-By($Parent, $Property, $Value) {
    $Condition = [Windows.Automation.PropertyCondition]::new($Property, $Value)
    return $Parent.FindFirst($Descendants, $Condition)
}

function Invoke-Button($Window, [string]$Label) {
    $Button = Wait-For $Label {
        $Named = [Windows.Automation.PropertyCondition]::new(
            [Windows.Automation.AutomationElement]::NameProperty, $Label)
        $IsButton = [Windows.Automation.PropertyCondition]::new(
            [Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
        $Window.FindFirst($Descendants, ([Windows.Automation.AndCondition]::new($Named, $IsButton)))
    }
    $Button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
}

function Open-Dialog([string]$Title) {
    # A helper process owns the dialog. Match the parent PID as well as its title.
    return Wait-For $Title {
        foreach ($Child in Get-CimInstance Win32_Process -Filter "ParentProcessId = $($App.Id)") {
            $Process = Get-Process -Id $Child.ProcessId -ErrorAction SilentlyContinue
            if ($Process -and $Process.MainWindowTitle -eq $Title) {
                return [Windows.Automation.AutomationElement]::FromHandle($Process.MainWindowHandle)
            }
        }
    }
}

# The native helper records GetFolder on the first OnFolderChange. Check
# that exact dialog before interacting with the folder or opening a file.
function Check-Examples($Dialog, [string]$Route) {
    $PickerId = $Dialog.Current.ProcessId
    $FolderFile = Join-Path $Scratch.FullName "picker-folder-$PickerId.txt"
    $Log = Join-Path $Scratch.FullName 'picker.txt'
    $Address = Wait-For "$Route initial Shell folder from picker $PickerId" {
        if (Test-Path -LiteralPath $FolderFile -PathType Leaf) {
            $Value = Get-Content -LiteralPath $FolderFile -Raw -Encoding UTF8
            if ($Value -and $Value.EndsWith("`n")) { return $Value.TrimEnd([char]10, [char]13) }
        }
    }
    "$Route picker $PickerId reported [$Address]; expected [$Examples]" |
        Out-File -Append -Encoding utf8 $Log
    if (![string]::Equals($Address.TrimEnd('\'), $Examples.TrimEnd('\'), [StringComparison]::OrdinalIgnoreCase)) {
        throw "$Route opened [$Address]; expected [$Examples]"
    }
    foreach ($Direction in 'downstream','upstream') {
        $null = Wait-For "$Route visible $Direction folder" {
            $Item = Find-By $Dialog ([Windows.Automation.AutomationElement]::NameProperty) $Direction
            if ($Item -and !$Item.Current.IsOffscreen) { return $Item }
        }
    }
    "$Route downstream and upstream folders visible" | Out-File -Append -Encoding utf8 $Log
}

function Select-File($Dialog, [string]$Path) {
    $Edit = Wait-For 'native filename edit' {
        $NameControl = Find-By $Dialog ([Windows.Automation.AutomationElement]::AutomationIdProperty) 'FileNameControlHost'
        if ($NameControl) {
            return Find-By $NameControl ([Windows.Automation.AutomationElement]::ControlTypeProperty) ([Windows.Automation.ControlType]::Edit)
        }
    }
    $Edit.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue($Path)
    $Accept = Wait-For 'native file dialog accept button' {
        Find-By $Dialog ([Windows.Automation.AutomationElement]::AutomationIdProperty) '1'
    }
    $Accept.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
}

function Send-Shortcut([string]$Keys) {
    if (!$Shell.AppActivate($App.Id)) { throw 'Cannot focus the test workbench' }
    $Shell.SendKeys($Keys)
}

function Cancel-Open($Dialog) {
    $PickerId = $Dialog.Current.ProcessId
    Invoke-Button $Dialog 'Cancel'
    $null = Wait-For 'isolated picker exit' { !(Get-Process -Id $PickerId -ErrorAction SilentlyContinue) }
}

# Use an actual installed shortcut when supplied. Its target is the PID we own.
$PriorEvidence = $env:MERLIN_TEST_PICKER_EVIDENCE
try {
    $env:MERLIN_TEST_PICKER_EVIDENCE = $Scratch.FullName
    $App = Start-Process -FilePath $Launcher -WorkingDirectory $Scratch.FullName -PassThru
} finally {
    $env:MERLIN_TEST_PICKER_EVIDENCE = $PriorEvidence
}
try {
    $Window = Wait-For 'MERLIN main window' {
        $App.Refresh()
        if ($App.MainWindowHandle -ne [IntPtr]::Zero) {
            return [Windows.Automation.AutomationElement]::FromHandle($App.MainWindowHandle)
        }
    }
    Invoke-Button $Window 'Configure WorkBench'
    Invoke-Button $Window ('Open Existing' + [char]0x2026)
    $Dialog = Open-Dialog 'Open MERLIN Workbench'
    Check-Examples $Dialog 'Configure / Open Existing'
    Cancel-Open $Dialog

    Send-Shortcut '^o'
    $Dialog = Open-Dialog 'Open MERLIN Workbench'
    Check-Examples $Dialog 'File / Open'
    Select-File $Dialog $Relative
    $null = Wait-For 'accepted project with enabled Start' {
        $Start = Find-By $Window ([Windows.Automation.AutomationElement]::NameProperty) 'Start simulation'
        if ($Start -and $Start.Current.IsEnabled) { return $Start }
    }
    Send-Shortcut '^o'
    Cancel-Open (Open-Dialog 'Open MERLIN Workbench')
    Send-Shortcut '^+s'
    Select-File (Open-Dialog 'Save MERLIN Workbench') $Saved
    $null = Wait-For 'saved project' { Test-Path -LiteralPath $Saved -PathType Leaf }
    # Workbench JSON member order is insignificant. Compare the accepted source,
    # profile and measurement sections after the saved envelope is reopened.
    @'
import json
from pathlib import Path
import sys
original, saved = (json.loads(Path(path).read_bytes()) for path in sys.argv[1:])
assert saved["direction"] == "downstream"
restored = json.loads(saved["contents"]["workbench"])
assert restored["sections"] == original["sections"]
assert restored["transmission"] == original["transmission"]
'@ | python - $Original $Saved
    if ($LASTEXITCODE -ne 0) { throw 'Open, Cancel and Save As changed the loaded project' }
    if ((Get-FileHash -LiteralPath $Original).Hash -ne $OriginalHash) { throw 'Original example changed' }
} finally {
    if (!$App.HasExited) {
        # An assertion can fail with our isolated picker still open.
        Get-CimInstance Win32_Process -Filter "ParentProcessId = $($App.Id)" |
            Where-Object { $_.ExecutablePath -eq $App.Path -and $_.CommandLine -match '--native-[\w-]+-picker' } |
            ForEach-Object { Stop-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }
        $null = $App.CloseMainWindow()
        if (!$App.WaitForExit($CloseTimeoutMilliseconds)) {
            $App.Kill()
            $App.WaitForExit()
        }
    }
    $App.Dispose()
}
