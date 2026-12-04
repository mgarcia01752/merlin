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

# The English Windows CI image exposes "Address: <path>" on the breadcrumb
# toolbar. The native location editor exposes the filesystem path directly.
function Test-PickerAddress([string]$Observed, [string]$Expected) {
    $AddressPrefix = 'Address: '
    if ($Observed.StartsWith($AddressPrefix, [StringComparison]::OrdinalIgnoreCase)) {
        $Observed = $Observed.Substring($AddressPrefix.Length)
    }
    return [string]::Equals($Observed.TrimEnd('\'), $Expected.TrimEnd('\'),
        [StringComparison]::OrdinalIgnoreCase)
}

function Check-Examples($Dialog, [string]$Route) {
    foreach ($Direction in 'downstream','upstream') {
        $null = Wait-For "$Route visible $Direction folder" {
            $Item = Find-By $Dialog ([Windows.Automation.AutomationElement]::NameProperty) $Direction
            if ($Item -and !$Item.Current.IsOffscreen) { return $Item }
        }
    }
    $IsToolbar = [Windows.Automation.PropertyCondition]::new(
        [Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::ToolBar)
    $Observation = @{ Toolbars = ''; Focus = ''; Value = ''; RequestedEditor = $false }
    $Log = Join-Path $Scratch.FullName 'picker.txt'
    try {
        $Address = Wait-For "$Route address $Examples" {
            $Toolbars = $Dialog.FindAll($Descendants, $IsToolbar)
            $Names = foreach ($Toolbar in $Toolbars) {
                if (!$Toolbar.Current.IsOffscreen) { $Toolbar.Current.Name }
            }
            $Observation.Toolbars = $Names -join ' | '
            foreach ($Name in $Names) {
                if (Test-PickerAddress $Name $Examples) { return "breadcrumb [$Name]" }
            }

            # Fall back to the address editor. Activate only our picker and
            # send the shortcut once, without changing its current directory.
            if (!$Observation.RequestedEditor -and $Shell.AppActivate($Dialog.Current.ProcessId)) {
                $Observation.RequestedEditor = $true
                $Shell.SendKeys('%d')
            }
            $Focused = [Windows.Automation.AutomationElement]::FocusedElement
            if (!$Focused) { return }
            $State = $Focused.Current
            $Observation.Focus = "pid=$($State.ProcessId), type=$($State.ControlType.ProgrammaticName), id=$($State.AutomationId)"
            if (!$Observation.RequestedEditor -or $State.ProcessId -ne $Dialog.Current.ProcessId -or
                $State.ControlType -ne [Windows.Automation.ControlType]::Edit) { return }
            $Pattern = $null
            if ($Focused.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern, [ref]$Pattern)) {
                $Observation.Value = $Pattern.Current.Value
                if (Test-PickerAddress $Observation.Value $Examples) { return "editor [$($Observation.Value)]" }
            }
        }
    } catch {
        $Detail = "$Route expected [$Examples]; visible toolbars [$($Observation.Toolbars)]; focus [$($Observation.Focus)]; edit value [$($Observation.Value)]"
        $Detail | Out-File -Append -Encoding utf8 $Log
        Write-Warning $Detail
        throw
    }
    Write-Output "$Route - $Address (downstream and upstream visible)" |
        Out-File -Append -Encoding utf8 $Log
}

function Select-File($Dialog, [string]$Path) {
    $Edit = Wait-For 'native filename edit' {
        $NameControl = Find-By $Dialog ([Windows.Automation.AutomationElement]::AutomationIdProperty) 'FileNameControlHost'
        if ($NameControl) {
            return Find-By $NameControl ([Windows.Automation.AutomationElement]::ControlTypeProperty) ([Windows.Automation.ControlType]::Edit)
        }
    }
    $Edit.SetFocus()
    $Edit.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue($Path)
    $Shell.SendKeys('{ENTER}')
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
$App = Start-Process -FilePath $Launcher -WorkingDirectory $Scratch.FullName -PassThru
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
