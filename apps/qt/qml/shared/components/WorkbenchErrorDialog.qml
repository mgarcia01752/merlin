/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import "../presentation"

WorkbenchDialog {
    id: dialog
    objectName: "workbenchErrorPopup"
    readonly property string message: details.value ? details.value.message : ""
    readonly property int preferredWidth: 520
    readonly property int viewportInset: 24
    readonly property int maximumMessageHeight: 280
    property Item retryField: null
    property PresentationOwner detailCoverage: PresentationOwner {
        id: details
        theme: dialog.theme
    }

    /** Admit the action and original diagnostic before showing or updating the modal. */
    function report(action, diagnostic, field = null) {
        if (!diagnostic || (visible && message === diagnostic))
            return
        if (!details.replace({action: action, message: diagnostic})) {
            if (!details.replace({action: qsTr("Workbench error"),
                    message: qsTr("The error details exceed the display limit.")})) {
                theme.presentationAdmissionRejected = true
                return
            }
        }
        retryField = field
        if (!visible)
            openChecked()
    }

    title: details.value ? details.value.action : ""
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredWidth, parent ? parent.width - viewportInset * 2 : preferredWidth)
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    background: Rectangle {
        color: dialog.theme.panel
        border.color: dialog.theme.line
    }
    standardButtons: Dialog.Ok
    onOpened: {
        const button = standardButton(Dialog.Ok)
        if (button) button.forceActiveFocus(Qt.PopupFocusReason)
    }
    onClosed: {
        details.clear()
        if (retryField && retryField.visible && retryField.enabled)
            retryField.forceActiveFocus(Qt.PopupFocusReason)
        retryField = null
    }
    contentItem: ScrollView {
        contentWidth: availableWidth
        implicitHeight: Math.min(body.implicitHeight, dialog.maximumMessageHeight)
        Label {
            id: body
            objectName: "workbenchErrorMessage"
            width: parent.width
            text: dialog.message
            color: dialog.theme.text
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            Accessible.name: text
        }
    }
}
