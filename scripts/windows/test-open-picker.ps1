#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
# Drive the real Qt window and its isolated Common Item Dialog on a disposable desktop.
# Run the UI Automation client in desktop Windows PowerShell with -MTA.
param(
    [Parameter(Mandatory)][string]$Launcher,
    [Parameter(Mandatory)][string]$Examples,
    [Parameter(Mandatory)][string]$Evidence
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -Path "$PSScriptRoot/PickerControls.cs"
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
$Started = Get-Date
"Launcher: $Launcher; launch directory: $($Scratch.FullName)" |
    Out-File -Encoding utf8 (Join-Path $Scratch.FullName 'picker.txt')

# Reacquire UI Automation elements while the native window is being constructed.
function Wait-For([string]$Description, [scriptblock]$Find, [int]$Seconds = $DeadlineSeconds) {
    $Timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        try {
            $Result = & $Find
            if ($Result) { return $Result }
        } catch [Windows.Automation.ElementNotAvailableException] {}
        Start-Sleep -Milliseconds $PollMilliseconds
    } while ($Timer.Elapsed.TotalSeconds -lt $Seconds)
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

function Open-Dialog([string]$Title, [int]$Seconds = $DeadlineSeconds) {
    # A helper process owns the dialog. Match the parent PID as well as its title.
    return Wait-For $Title {
        foreach ($Child in Get-CimInstance Win32_Process -Filter "ParentProcessId = $($App.Id)") {
            $Process = Get-Process -Id $Child.ProcessId -ErrorAction SilentlyContinue
            if ($Process -and $Process.MainWindowTitle -eq $Title) {
                return [Windows.Automation.AutomationElement]::FromHandle($Process.MainWindowHandle)
            }
        }
    } $Seconds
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

function Select-File($Dialog, [string]$Path, [switch]$Save) {
    $Handle = (Get-Process -Id $Dialog.Current.ProcessId).MainWindowHandle
    $Editor = Wait-For 'native filename edit' {
        $Native = [PickerControls]::FindFileName($Handle, $Save.IsPresent)
        if ($Native -ne [IntPtr]::Zero) { return $Native }
        $IdKey = [Windows.Automation.AutomationElement]::AutomationIdProperty
        $ClassKey = [Windows.Automation.AutomationElement]::ClassNameProperty
        $HostControl = Find-By $Dialog $IdKey 'FileNameControlHost'
        if ($HostControl) {
            $Edit = Find-By $HostControl $ClassKey 'Edit'
            if ($Edit) { return $Edit }
        }
    }
    if ($Save) {
        # Updating the caption alone can leave the Shell's selected source
        # filename active. Replace the selection in one operation in the focused edit.
        $EditHandle = if ($Editor -is [IntPtr]) { $Editor } else { [IntPtr]$Editor.Current.NativeWindowHandle }
        if (!$Shell.AppActivate($Dialog.Current.ProcessId)) { throw 'Cannot activate the owned Save dialog' }
        [PickerControls]::FocusFileName($Handle, $EditHandle)
        $null = Wait-For 'focus on the native Save filename' {
            [PickerControls]::HasKeyboardFocus($EditHandle)
        }
        [PickerControls]::ReplaceFileName($EditHandle, $Path)
        $Picker = Get-Process -Id $Dialog.Current.ProcessId
        if (!$Picker.WaitForInputIdle($CloseTimeoutMilliseconds)) { throw 'Save dialog did not become idle' }
        $Actual = [PickerControls]::ReadFileName($EditHandle, $Path.Length)
        if ($Actual -cne $Path) { throw "Save filename reads [$Actual]; expected [$Path]" }
        [PickerControls]::SubmitFileName($Handle, $EditHandle)
        return
    }
    if ($Editor -is [IntPtr]) {
        [PickerControls]::SetFileName($Editor, $Path)
    } elseif ($Editor.Current.NativeWindowHandle) {
        [PickerControls]::SetFileName([IntPtr]$Editor.Current.NativeWindowHandle, $Path)
    } else {
        $Editor.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue($Path)
    }
    [PickerControls]::Accept($Handle)
}

function Invoke-MenuControl($Item) {
    $Pattern = $null
    if ($Item.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$Pattern)) {
        $Pattern.Invoke()
    } elseif ($Item.TryGetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$Pattern)) {
        $Pattern.Expand()
    } else {
        $Item.GetCurrentPattern([Windows.Automation.LegacyIAccessiblePattern]::Pattern).DoDefaultAction()
    }
}

function Open-FileMenuDialog([string]$Action, [string]$Shortcut, [string]$Title) {
    # The runner can deny keyboard focus after the isolated dialog exits.
    # Use the same visible File menu action if its shortcut was not delivered.
    if ($Shell.AppActivate($App.Id)) {
        $Shell.SendKeys($Shortcut)
        try { return Open-Dialog $Title 5 } catch { Write-Verbose $_ }
    }
    $NameKey = [Windows.Automation.AutomationElement]::NameProperty
    $FileMenu = Wait-For 'Qt File menu' {
        foreach ($Label in 'File','&File') {
            $Menu = Find-By $Window $NameKey $Label
            if ($Menu -and !$Menu.Current.IsOffscreen) { return $Menu }
        }
    }
    Invoke-MenuControl $FileMenu
    $MenuItem = Wait-For "Qt File / $Action" {
        $Owned = [Windows.Automation.PropertyCondition]::new(
            [Windows.Automation.AutomationElement]::ProcessIdProperty, $App.Id)
        $Windows = [Windows.Automation.AutomationElement]::RootElement.FindAll(
            [Windows.Automation.TreeScope]::Children, $Owned)
        foreach ($Top in $Windows) {
            $Item = Find-By $Top $NameKey $Action
            if ($Item -and $Item.Current.IsEnabled -and !$Item.Current.IsOffscreen) { return $Item }
        }
    }
    Invoke-MenuControl $MenuItem
    return Open-Dialog $Title
}

# Draining the picker process and adopting its result are separate events.
function Wait-Ready([string]$Description) {
    $null = Wait-For $Description {
        $Named = [Windows.Automation.PropertyCondition]::new(
            [Windows.Automation.AutomationElement]::NameProperty, 'Start simulation')
        foreach ($Start in $Window.FindAll($Descendants, $Named)) {
            if ($Start.Current.IsEnabled -and !$Start.Current.IsOffscreen) { return $Start }
        }
    }
}

function Cancel-Dialog($Dialog) {
    $PickerId = $Dialog.Current.ProcessId
    # WM_CLOSE on the owned Open dialog invokes the Shell's Cancel action.
    $Picker = Get-Process -Id $PickerId
    if (!$Picker.CloseMainWindow()) { throw "Could not cancel picker $PickerId" }
    $null = Wait-For 'isolated picker exit' { !(Get-Process -Id $PickerId -ErrorAction SilentlyContinue) }
}

# Use an actual installed shortcut when supplied. Its target is the PID we own.
$PriorEvidence = $env:MERLIN_TEST_PICKER_EVIDENCE
try {
    $env:MERLIN_TEST_PICKER_EVIDENCE = $Scratch.FullName
    $LaunchOptions = @{FilePath=$Launcher; WorkingDirectory=$Scratch.FullName; PassThru=$true}
    if ([IO.Path]::GetExtension($Launcher) -eq '.exe') {
        $LaunchOptions.RedirectStandardError = Join-Path $Scratch.FullName 'app-stderr.txt'
    }
    $App = Start-Process @LaunchOptions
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
    $WorkbenchHandle = $App.MainWindowHandle
    Invoke-Button $Window 'Configure WorkBench'
    Invoke-Button $Window ('Open Existing' + [char]0x2026)
    $Dialog = Open-Dialog 'Open MERLIN Workbench'
    Check-Examples $Dialog 'Configure / Open Existing'
    Cancel-Dialog $Dialog

    $Dialog = Open-FileMenuDialog 'Open' '^o' 'Open MERLIN Workbench'
    Check-Examples $Dialog 'File / Open'
    Select-File $Dialog $Relative
    Wait-Ready 'accepted project with enabled Start'
    Cancel-Dialog (Open-FileMenuDialog 'Open' '^o' 'Open MERLIN Workbench')
    Wait-Ready 'ready after cancelling Open'
    $Dialog = Open-FileMenuDialog 'Save As' '^+s' 'Save MERLIN Workbench'
    if (![PickerControls]::Responds($WorkbenchHandle)) {
        throw 'Workbench GUI thread stopped dispatching messages during native Save As'
    }
    $SaveResult = Join-Path $Scratch.FullName "picker-save-$($Dialog.Current.ProcessId).txt"
    Select-File $Dialog $Saved -Save
    $Selection = Wait-For 'native Save result' {
        if (Test-Path -LiteralPath $SaveResult -PathType Leaf) {
            $Text = Get-Content -LiteralPath $SaveResult -Raw -Encoding UTF8
            if ($Text -and $Text.EndsWith("`n")) { return $Text.TrimEnd([char]10, [char]13) }
        }
    }
    $Uri = $null
    if (![Uri]::TryCreate($Selection, [UriKind]::Absolute, [ref]$Uri) -or !$Uri.IsFile -or
        ![string]::Equals($Uri.LocalPath, $Saved, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Native Save returned [$Selection]; expected [$Saved]"
    }
    $null = Wait-For 'saved project' {
        if ($App.HasExited) { throw "Workbench exited after Save with code $($App.ExitCode)" }
        Test-Path -LiteralPath $Saved -PathType Leaf
    }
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
} catch {
    # Preserve the exposed controls of our app and its picker on a hosted failure.
    $Failure = $_
    $FailureLog = Join-Path $Scratch.FullName 'failure.txt'
    $Failure | Out-String | Out-File -Encoding utf8 $FailureLog
    $App.Refresh()
    if ($App.HasExited) { "Workbench exit code: $($App.ExitCode)" | Out-File -Append -Encoding utf8 $FailureLog }
    Get-WinEvent -FilterHashtable @{LogName='Application'; StartTime=$Started; Id=1000,1001} -ErrorAction SilentlyContinue |
        Where-Object { $_.Message -like '*merlin-qt*' } | Select-Object -First 3 -ExpandProperty Message |
        Out-File -Append -Encoding utf8 $FailureLog
    foreach ($Process in @($App) + @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($App.Id)" |
            ForEach-Object { Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue })) {
        [PickerControls]::VisibleWindows([uint32]$Process.Id) |
            Out-File -Append -Encoding utf8 $FailureLog
        try {
            $Owned = [Windows.Automation.PropertyCondition]::new(
                [Windows.Automation.AutomationElement]::ProcessIdProperty, $Process.Id)
            $Windows = [Windows.Automation.AutomationElement]::RootElement.FindAll(
                [Windows.Automation.TreeScope]::Children, $Owned)
            $Windows | ForEach-Object {
                $_
                $_.FindAll($Descendants, [Windows.Automation.Condition]::TrueCondition)
            } | Select-Object -First 400 |
                ForEach-Object {
                    $Node = $_.Current
                    "$($Node.ControlType.ProgrammaticName) id=[$($Node.AutomationId)] name=[$($Node.Name)] class=[$($Node.ClassName)]"
                } | Out-File -Encoding utf8 (Join-Path $Scratch.FullName "controls-$($Process.Id).txt")
        } catch { Write-Warning "Could not inspect controls for $($Process.Id): $_" }
    }
    throw $Failure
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
