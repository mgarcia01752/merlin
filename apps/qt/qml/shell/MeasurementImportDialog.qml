/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"

WorkbenchDialog {
    id: dialog
    required property var member
    required property string direction
    required property int acceptedCount
    required property int rejectionNumber
    required property int rejectionCount
    signal removeRequested()
    signal restartRequested()
    readonly property var issue: member?.issue ?? null
    readonly property int gutter: 12
    readonly property int preferredDialogWidth: 588
    readonly property bool hasValues: issue?.accepted != null || issue?.incoming != null
    objectName: "pnmDropError"
    title: direction === "upstream" ? qsTr("Upstream measurement import") : qsTr("Downstream measurement import")
    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: true
    width: Math.min(preferredDialogWidth, parent ? parent.width - 2 * gutter : preferredDialogWidth)
    height: Math.min(implicitHeight, parent ? parent.height - 2 * gutter : implicitHeight)
    padding: gutter

    component GridText: Label {
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: dialog.theme.text
    }

    contentItem: ScrollView {
        id: scroller
        implicitHeight: body.implicitHeight
        contentWidth: availableWidth
        clip: true
        ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
        ColumnLayout {
            id: body
            width: scroller.availableWidth
            spacing: dialog.gutter
            ColumnLayout {
                spacing: 3
                Layout.fillWidth: true
                GridText {
                    color: dialog.theme.statusAttention
                    font.bold: true
                    text: dialog.issue?.category ?? ""
                }
                GridText { text: dialog.issue?.explanation ?? "" }
            }
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: metadata.implicitHeight + 2 * dialog.gutter
                color: dialog.theme.background
                border.color: dialog.theme.line
                radius: 6
                GridLayout {
                    id: metadata
                    anchors.fill: parent
                    anchors.margins: dialog.gutter
                    columns: 2
                    rowSpacing: 6
                    columnSpacing: dialog.gutter
                    Label { text: qsTr("Dropped file"); color: dialog.theme.muted }
                    GridText { font.bold: true; text: dialog.member?.file ?? "" }
                    Label { visible: !!dialog.member?.kind; text: qsTr("Measurement"); color: dialog.theme.muted }
                    GridText { visible: !!dialog.member?.kind; text: dialog.member?.kindLabel ?? dialog.member?.kind ?? "" }
                    Label { text: qsTr("Field"); color: dialog.theme.muted }
                    GridText { text: dialog.issue?.field ?? "" }
                }
            }
            RowLayout {
                Layout.fillWidth: true
                visible: dialog.hasValues
                spacing: dialog.gutter
                Repeater {
                    model: [qsTr("In Workbench"), qsTr("In dropped file")]
                    ColumnLayout {
                        id: comparison
                        required property int index
                        required property string modelData
                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        Layout.alignment: Qt.AlignTop
                        spacing: 4
                        readonly property var value: index === 0 ? dialog.issue?.accepted : dialog.issue?.incoming
                        GridText { text: comparison.modelData; color: dialog.theme.muted }
                        GridText {
                            text: comparison.value ?? qsTr("Unavailable")
                            font.bold: true
                            color: comparison.index === 0 ? dialog.theme.text : dialog.theme.statusAttention
                        }
                    }
                }
            }
            GridText {
                visible: dialog.rejectionCount > 1 || dialog.acceptedCount > 0
                color: dialog.theme.muted
                text: qsTr("%1 accepted · Rejected file %2 of %3")
                    .arg(dialog.acceptedCount).arg(dialog.rejectionNumber).arg(dialog.rejectionCount)
            }
        }
    }
    footer: GridLayout {
        id: actions
        readonly property bool inline: dialog.width >= removeButton.implicitWidth + restartButton.implicitWidth
            + cancelButton.implicitWidth + 4 * dialog.gutter
        columns: inline ? 4 : 1
        columnSpacing: dialog.gutter / 2
        rowSpacing: columnSpacing
        Item { Layout.fillWidth: true; visible: actions.inline }
        WorkbenchActionButton {
            id: removeButton
            Layout.leftMargin: actions.inline ? 0 : dialog.gutter
            Layout.rightMargin: actions.inline ? 0 : dialog.gutter
            Layout.bottomMargin: actions.inline ? dialog.gutter : 0
            Layout.fillWidth: !actions.inline
            theme: dialog.theme
            primary: true
            text: qsTr("Remove Dropped File")
            onClicked: dialog.removeRequested()
        }
        WorkbenchActionButton {
            id: restartButton
            Layout.leftMargin: actions.inline ? 0 : dialog.gutter
            Layout.rightMargin: actions.inline ? 0 : dialog.gutter
            Layout.bottomMargin: actions.inline ? dialog.gutter : 0
            Layout.fillWidth: !actions.inline
            theme: dialog.theme
            text: qsTr("Restart Selected Workbench")
            onClicked: dialog.restartRequested()
        }
        WorkbenchActionButton {
            id: cancelButton
            Layout.leftMargin: actions.inline ? 0 : dialog.gutter
            Layout.rightMargin: dialog.gutter
            Layout.bottomMargin: dialog.gutter
            Layout.fillWidth: !actions.inline
            theme: dialog.theme
            text: qsTr("Cancel")
            onClicked: dialog.reject()
        }
    }
}
