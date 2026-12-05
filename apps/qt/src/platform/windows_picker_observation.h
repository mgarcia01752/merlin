/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
#pragma once
#include <shobjidl.h>
#include <wrl.h>
#include <QDir>
#include <QFile>
#include <QtEnvironmentVariables>

inline QString windowsPickerEvidenceDirectory() {
    const auto path = QDir::fromNativeSeparators(qEnvironmentVariable("MERLIN_TEST_PICKER_EVIDENCE"));
    return !path.isEmpty() && QDir::isAbsolutePath(path) ? path : QString();
}

// The native result is the boundary between dialog input and project I/O.
inline void recordWindowsSaveSelection(const QString &result) {
    const auto directory = windowsPickerEvidenceDirectory();
    if (directory.isEmpty()) {
        return;
    }
    QFile output(QDir(directory).filePath(QStringLiteral("picker-save-%1.txt").arg(GetCurrentProcessId())));
    if (output.open(QIODevice::WriteOnly | QIODevice::NewOnly)) {
        output.write(result.isEmpty() ? QByteArray("Cancelled\n") : result.toUtf8() + '\n');
    }
}

// Opt-in acceptance evidence from the first navigation of the displayed
// Common Item Dialog. The expected path is known only to the test driver.
class WindowsPickerObservation final : public Microsoft::WRL::RuntimeClass<
    Microsoft::WRL::RuntimeClassFlags<Microsoft::WRL::ClassicCom>, IFileDialogEvents> {
public:
    explicit WindowsPickerObservation(const QString &directory)
        : output(QDir(directory).filePath(QStringLiteral("picker-folder-%1.txt")
              .arg(GetCurrentProcessId()))) {}

    HRESULT STDMETHODCALLTYPE OnFolderChange(IFileDialog *dialog) override {
        if (observed) {
            return S_OK;
        }
        observed = true;
        Microsoft::WRL::ComPtr<IShellItem> folder;
        HRESULT status = dialog->GetFolder(folder.GetAddressOf());
        PWSTR path = nullptr;
        if (SUCCEEDED(status)) {
            status = folder->GetDisplayName(SIGDN_FILESYSPATH, &path);
        }
        const QString observation = SUCCEEDED(status) ? QString::fromWCharArray(path)
            : QStringLiteral("GetFolder/GetDisplayName HRESULT 0x%1")
                .arg(static_cast<quint32>(status), 8, 16, QLatin1Char('0'));
        CoTaskMemFree(path);
        if (output.open(QIODevice::WriteOnly | QIODevice::NewOnly)) {
            output.write(observation.toUtf8() + '\n');
            output.close();
        }
        return S_OK;
    }

    HRESULT STDMETHODCALLTYPE OnFileOk(IFileDialog *) override { return S_OK; }
    HRESULT STDMETHODCALLTYPE OnFolderChanging(IFileDialog *, IShellItem *) override { return S_OK; }
    HRESULT STDMETHODCALLTYPE OnSelectionChange(IFileDialog *) override { return S_OK; }
    HRESULT STDMETHODCALLTYPE OnTypeChange(IFileDialog *) override { return S_OK; }
    HRESULT STDMETHODCALLTYPE OnShareViolation(IFileDialog *, IShellItem *, FDE_SHAREVIOLATION_RESPONSE *response) override {
        *response = FDESVR_DEFAULT;
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnOverwrite(IFileDialog *, IShellItem *, FDE_OVERWRITE_RESPONSE *response) override {
        *response = FDEOR_DEFAULT;
        return S_OK;
    }

private:
    QFile output;
    bool observed = false;
};
