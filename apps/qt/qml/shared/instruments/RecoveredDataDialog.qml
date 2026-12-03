/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

WorkbenchDialog {
    id: report
    required property var reportView
    readonly property bool hasDetails: (reportView?.rows?.length || 0) > 0
    title: qsTr("PRBS-RX / Recovered Data")
    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: true
    focus: true
    onAboutToHide: details.close()
    onHasDetailsChanged: if (!hasDetails) details.close()

    readonly property RecoveredDataDetailsDialog detailsPopup: RecoveredDataDetailsDialog {
        id: details
        parent: report.parent
        theme: report.theme
        rows: visible && report.hasDetails ? report.reportView.rows : []
        width: Math.min(preferredWidth, report.width)
        height: Math.min(implicitHeight, report.height)
    }
    footer: Pane {
        contentItem: RowLayout {
            Item { Layout.fillWidth: true }
            WorkbenchActionButton {
                objectName: "prbsReportDetails"
                theme: report.theme
                text: qsTr("Report details…")
                enabled: report.hasDetails
                onClicked: details.openChecked()
            }
            WorkbenchActionButton {
                objectName: "prbsReportClose"
                theme: report.theme
                text: qsTr("Close")
                onClicked: report.close()
            }
        }
    }
}
