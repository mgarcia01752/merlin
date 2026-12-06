/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/presentation"

Item {
    id: root
    required property var theme
    required property string direction
    required property bool blank
    required property bool available
    property bool working: false
    readonly property int inset: 12
    readonly property int maximumFiles: 256 // Presentation cap mirrors the native collection guard.
    signal filesOffered(var urls)
    signal cancelRequested()
    signal restartRequested()
    property int failureIndex: 0
    property string origin: ""
    property string dragDirection: ""
    // A short receipt names accepted sources without retaining their measurements.
    PresentationOwner { id: receipt; theme: root.theme }
    Timer { id: clearReceipt; interval: 6000; onTriggered: receipt.clear() }
    onDirectionChanged: { receipt.clear(); if (working) cancelRequested() }
    PresentationOwner { id: failures; theme: root.theme }
    readonly property var member: failures.value?.members?.[failureIndex] ?? null
    function report(origin, members) {
        const rejected = members.filter(row => row.stage === "Rejected")
        const accepted = members.filter(row => row.stage === "Accepted")
        if (accepted.length && receipt.replace({count: accepted.length, file: accepted[accepted.length - 1].file,
                kind: accepted[accepted.length - 1].kindLabel ?? accepted[accepted.length - 1].kind})) {
            clearReceipt.restart()
        }
        if (!rejected.length) return
        root.origin = origin
        failureIndex = 0
        if (failures.replace({members: rejected, acceptedCount: accepted.length})) errors.openChecked()
    }
    function advance() {
        if (failureIndex + 1 < failures.value.members.length) ++failureIndex
        else errors.close()
    }
    DropArea {
        id: target
        objectName: "pnmFileDropArea"
        anchors.fill: parent
        enabled: root.available && !root.working
        onEntered: drag => {
            root.dragDirection = root.direction
            drag.accepted = drag.hasUrls && !drag.source
        }
        onDropped: drop => {
            if (!drop.hasUrls || drop.source || root.dragDirection !== root.direction) { drop.accepted = false; return }
            if (drop.urls.length > root.maximumFiles) {
                root.report(root.direction, [{file: qsTr("Selection"),stage:"Rejected",
                    issue:{category:qsTr("Resource limit"),field:"file_count",
                    explanation:qsTr("Drop up to %1 files at once.").arg(root.maximumFiles)}}])
            } else root.filesOffered(Array.from(drop.urls, url => url.toString()))
            drop.accept(Qt.CopyAction)
        }
    }
    Rectangle {
        anchors.fill: parent
        color: "transparent"
        visible: target.containsDrag
        border.width: 2
        border.color: root.theme.accent
    }
    Pane {
        id: hint
        readonly property bool hasReceipt: !!receipt.value && !target.containsDrag && !root.working
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottomMargin: root.inset
        width: Math.min(implicitWidth, root.width - 2 * root.inset)
        visible: root.available && (root.blank || target.containsDrag || root.working || receipt.value)
        horizontalPadding: root.inset
        verticalPadding: root.inset / 2
        background: Rectangle {
            color: root.theme.panel
            radius: 6
            border.color: target.containsDrag ? root.theme.accent : root.theme.line
        }
        contentItem: RowLayout {
            spacing: root.inset
            Label {
                color: root.theme.accent
                font.bold: true
                text: root.working ? qsTr("Checking…") : hint.hasReceipt
                    ? qsTr("%1 accepted").arg(receipt.value.count) : qsTr("Drop files")
            }
            Rectangle { implicitWidth: 1; Layout.fillHeight: true; color: root.theme.line }
            Label {
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                elide: Text.ElideMiddle
                textFormat: Text.PlainText
                color: root.theme.text
                text: root.working ? qsTr("Validating measurements")
                    : hint.hasReceipt ? receipt.value.file + " · " + receipt.value.kind
                    : root.direction === "upstream" ? qsTr("UCD, CMTS RxMER or CM Pre-Equalization / Update")
                    : qsTr("Modulation Profile, CM RxMER or DS Channel Estimation")
            }
            WorkbenchActionButton {
                theme: root.theme
                text: qsTr("Cancel")
                visible: root.working
                onClicked: root.cancelRequested()
            }
        }
    }
    MeasurementImportDialog {
        id: errors
        theme: root.theme
        direction: root.origin
        member: root.member
        acceptedCount: failures.value?.acceptedCount ?? 0
        rejectionCount: failures.value?.members.length ?? 0
        rejectionNumber: root.failureIndex + 1
        onClosed: failures.clear()
        onRemoveRequested: root.advance()
        onRestartRequested: { close(); confirm.openChecked() }
    }
    WorkbenchDialog {
        id: confirm
        theme: root.theme
        parent: Overlay.overlay
        anchors.centerIn: parent
        modal: true
        title: qsTr("Restart %1 Workbench?").arg(root.origin)
        standardButtons: Dialog.Yes | Dialog.Cancel
        onAccepted: if (root.origin === root.direction) root.restartRequested()
    }
}
