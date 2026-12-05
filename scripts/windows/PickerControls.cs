// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;

// Operate an actual Common Item Dialog on the disposable Windows test desktop.
public static class PickerControls
{
    private const int FileNameCombo = 0x047c; // cmb13 in dlgs.h
    private const int FileNameEdit = 0x0480; // edt1 in dlgs.h
    // Observed Save filename HWND on the Windows Server 2022 Shell provider.
    private const int ShellSaveFileName = 1001;
    private const int AcceptId = 1; // IDOK in winuser.h
    private const uint ProbeWindow = 0x0000; // WM_NULL, dispatched by the window thread
    private const uint SetText = 0x000c; // WM_SETTEXT
    private const uint GetText = 0x000d; // WM_GETTEXT
    private const uint Command = 0x0111; // WM_COMMAND
    private const uint SetSelection = 0x00b1; // EM_SETSEL
    private const uint ReplaceSelection = 0x00c2; // EM_REPLACESEL
    private const uint ClickButton = 0x00f5; // BM_CLICK
    private const uint NextDialogControl = 0x0028; // WM_NEXTDLGCTL
    private const uint AbortIfHung = 0x0002; // SMTO_ABORTIFHUNG
    private const uint ControlTimeoutMs = 5000;
    private delegate bool VisitWindow(IntPtr handle, IntPtr state);
    [StructLayout(LayoutKind.Sequential)]
    private struct GuiThreadInfo
    {
        public int Size, Flags;
        public IntPtr Active, Focus, Capture, MenuOwner, MoveSize, Caret;
        public int Left, Top, Right, Bottom;
    }

    [DllImport("user32.dll")]
    private static extern bool GetGUIThreadInfo(uint thread, ref GuiThreadInfo state);
    [DllImport("user32.dll")]
    private static extern bool EnumWindows(VisitWindow visit, IntPtr state);
    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowText(IntPtr window, StringBuilder caption, int capacity);
    [DllImport("user32.dll")]
    private static extern bool IsWindowEnabled(IntPtr window);
    [DllImport("user32.dll")]
    private static extern bool EnumChildWindows(IntPtr parent, VisitWindow visit, IntPtr state);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetClassName(IntPtr window, StringBuilder name, int capacity);
    [DllImport("user32.dll")]
    private static extern int GetDlgCtrlID(IntPtr window);
    [DllImport("user32.dll")]
    private static extern IntPtr GetParent(IntPtr window);
    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr SendMessageTimeout(IntPtr window, uint message,
        IntPtr wParam, string value, uint flags, uint timeout, out IntPtr result);
    [DllImport("user32.dll", EntryPoint = "SendMessageTimeoutW", SetLastError = true)]
    private static extern IntPtr SendControlMessage(IntPtr window, uint message,
        IntPtr wParam, IntPtr lParam, uint flags, uint timeout, out IntPtr result);
    [DllImport("user32.dll", EntryPoint = "SendMessageTimeoutW", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr ReadControlText(IntPtr window, uint message,
        IntPtr capacity, StringBuilder value, uint flags, uint timeout, out IntPtr result);
    [DllImport("user32.dll", EntryPoint = "PostMessageW", SetLastError = true)]
    private static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);

    // Sending WM_NULL confirms that the GUI thread is processing messages.
    public static bool Responds(IntPtr handle)
    {
        IntPtr ignored;
        return handle != IntPtr.Zero && SendControlMessage(handle, ProbeWindow, IntPtr.Zero, IntPtr.Zero,
            AbortIfHung, ControlTimeoutMs, out ignored) != IntPtr.Zero;
    }

    // Native captions remain available when a process cannot serve UI Automation.
    public static string VisibleWindows(uint process)
    {
        var windows = new StringBuilder();
        EnumWindows(delegate(IntPtr window, IntPtr state) {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner == process && IsWindowVisible(window))
            {
                var caption = new StringBuilder(256);
                GetWindowText(window, caption, caption.Capacity);
                windows.AppendLine(String.Format("HWND {0} enabled={1} title=[{2}]",
                    window, IsWindowEnabled(window), caption));
            }
            return true;
        }, IntPtr.Zero);
        return windows.ToString();
    }

    // The address bar and search edit can coexist with the filename edit.
    // Only accept an Edit within the standard filename control hierarchy.
    public static IntPtr FindFileName(IntPtr dialog, bool save)
    {
        IntPtr edit = IntPtr.Zero;
        IntPtr saveEdit = IntPtr.Zero;
        int saveEditCount = 0;
        EnumChildWindows(dialog, delegate(IntPtr child, IntPtr state) {
            var name = new StringBuilder(256); // maximum Win32 window class name
            GetClassName(child, name, name.Capacity);
            if (!IsWindowVisible(child) || !String.Equals(name.ToString(), "Edit", StringComparison.OrdinalIgnoreCase))
                return true;
            if (save && GetDlgCtrlID(child) == ShellSaveFileName)
            {
                saveEdit = child;
                saveEditCount++;
            }
            for (var item = child; item != dialog && item != IntPtr.Zero; item = GetParent(item))
            {
                int id = GetDlgCtrlID(item);
                if (id == FileNameCombo || id == FileNameEdit)
                {
                    edit = child;
                    return false;
                }
            }
            return true;
        }, IntPtr.Zero);
        return edit == IntPtr.Zero && saveEditCount == 1 ? saveEdit : edit;
    }

    public static void SetFileName(IntPtr edit, string path)
    {
        IntPtr result;
        if (SendMessageTimeout(edit, SetText, IntPtr.Zero, path, AbortIfHung, ControlTimeoutMs, out result) == IntPtr.Zero
            || result == IntPtr.Zero)
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Setting the native filename failed");
    }

    // Replace the selection in one edit operation. Per-character input lets
    // Shell autocomplete intermediate directories while the path is being typed.
    public static void ReplaceFileName(IntPtr edit, string path)
    {
        if (!HasKeyboardFocus(edit))
            throw new InvalidOperationException("Save filename lost keyboard focus");
        IntPtr ignored;
        if (SendControlMessage(edit, SetSelection, IntPtr.Zero, new IntPtr(-1), AbortIfHung, ControlTimeoutMs, out ignored) == IntPtr.Zero)
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Selecting the Save filename failed");
        if (SendMessageTimeout(edit, ReplaceSelection, new IntPtr(1), path, AbortIfHung, ControlTimeoutMs, out ignored) == IntPtr.Zero)
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Replacing the Save filename failed");
    }

    public static void SubmitFileName(IntPtr dialog, IntPtr edit)
    {
        if (!HasKeyboardFocus(edit))
            throw new InvalidOperationException("Save filename lost keyboard focus");
        IntPtr save = IntPtr.Zero;
        EnumChildWindows(dialog, delegate(IntPtr child, IntPtr state) {
            if (GetDlgCtrlID(child) != AcceptId || !IsWindowVisible(child))
                return true;
            var name = new StringBuilder(256);
            GetClassName(child, name, name.Capacity);
            if (!String.Equals(name.ToString(), "Button", StringComparison.OrdinalIgnoreCase))
                return true;
            save = child;
            return false;
        }, IntPtr.Zero);
        if (save == IntPtr.Zero || !PostMessage(save, ClickButton, IntPtr.Zero, IntPtr.Zero))
            throw new InvalidOperationException("Could not click the native Save button");
    }

    public static string ReadFileName(IntPtr edit, int expectedLength)
    {
        // Allow a terminator and one extra unit so a matching prefix cannot pass.
        var text = new StringBuilder(expectedLength + 2);
        IntPtr ignored;
        if (ReadControlText(edit, GetText, new IntPtr(text.Capacity), text, AbortIfHung, ControlTimeoutMs, out ignored) == IntPtr.Zero)
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Reading the typed filename failed");
        return text.ToString();
    }

    public static void Accept(IntPtr dialog)
    {
        if (!PostMessage(dialog, Command, new IntPtr(AcceptId), IntPtr.Zero))
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Sending the dialog's OK command failed");
    }

    public static void FocusFileName(IntPtr dialog, IntPtr edit)
    {
        if (!PostMessage(dialog, NextDialogControl, edit, new IntPtr(1)))
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Focusing the native filename failed");
    }

    public static bool HasKeyboardFocus(IntPtr edit)
    {
        var state = new GuiThreadInfo();
        state.Size = Marshal.SizeOf(state);
        return edit != IntPtr.Zero && GetGUIThreadInfo(0, ref state) && state.Focus == edit;
    }
}
