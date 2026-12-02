/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

// view already belongs to the direction's admitted presentation owner.
ScrollView {
    id: panel
    objectName: "recoveredDataPanel"
    required property var theme
    required property var view
    required property string policyText
    required property string statusText
    required property string originText
    property bool canEnableComparison: false
    property bool policyEditable: false
    property bool fecEnabled: true
    property string fecButtonName: "verificationFecOpen"
    property string diagnostic: ""
    property string summaryName: "verificationSummary"
    property string absentSummary: ""
    signal enableRequested()
    signal fecRequested()
    readonly property real compactWidth: 650
    readonly property int cardPadding: 10
    readonly property int sectionSpacing: 12
    readonly property int chartHeight: 205
    readonly property var counters: view.metrics || []
    component MetricCard: Rectangle {
        id: card
        required property string valueName
        required property string caption
        required property var counter
        property string emptyValue: "—"
        Layout.fillWidth: true; Layout.preferredWidth: 1
        implicitHeight: box.implicitHeight + panel.cardPadding * 2
        radius: 6; color: panel.theme.panel; border.color: panel.theme.line
        ColumnLayout {
            id: box
            anchors.fill: parent; anchors.margins: panel.cardPadding
            Label {
                text: card.counter ? card.counter.label : card.caption; color: panel.theme.muted
                Layout.fillWidth: true; wrapMode: Text.Wrap
            }
            Label {
                objectName: card.valueName; text: card.counter ? card.counter.value : card.emptyValue
                color: card.counter && card.counter.alert ? panel.theme.statusAttention : panel.theme.text
                Layout.fillWidth: true; font.bold: true; font.pixelSize: 22; wrapMode: Text.WrapAnywhere
            }
        }
    }
    clip: true
    contentWidth: availableWidth
    ColumnLayout {
        width: panel.availableWidth
        spacing: panel.sectionSpacing
        Label {
            text: qsTr("Independent source comparison")
            color: panel.theme.accent; font.bold: true
        }
        GridLayout {
            Layout.fillWidth: true
            columns: width >= panel.compactWidth ? 2 : 1
            ColumnLayout {
                Layout.fillWidth: true
                Label { text: panel.policyText; color: panel.theme.text; font.bold: true; wrapMode: Text.Wrap; Layout.fillWidth: true }
                Label { objectName: "verificationStatus"; text: panel.statusText; color: panel.theme.text; wrapMode: Text.Wrap; Layout.fillWidth: true }
                Label { text: panel.originText; visible: text.length > 0; color: panel.theme.muted; wrapMode: Text.Wrap; Layout.fillWidth: true }
            }
            RowLayout {
                WorkbenchActionButton {
                    theme: panel.theme; objectName: "verificationApply"; text: qsTr("Enable Comparison")
                    visible: panel.policyEditable; enabled: panel.canEnableComparison
                    onClicked: panel.enableRequested()
                }
                WorkbenchActionButton {
                    theme: panel.theme; objectName: panel.fecButtonName; text: qsTr("Inspect FEC / LLR")
                    enabled: panel.fecEnabled; onClicked: panel.fecRequested()
                }
            }
        }
        Label {
            visible: text.length > 0; text: panel.diagnostic; color: panel.theme.statusAttention
            Layout.fillWidth: true; wrapMode: Text.Wrap
        }
        GridLayout {
            Layout.fillWidth: true; columns: width >= panel.compactWidth ? 4 : 2
            columnSpacing: panel.cardPadding; rowSpacing: panel.cardPadding
            MetricCard { valueName:"prbsComparedBits"; caption:qsTr("Compared bits"); counter:panel.counters[0] }
            MetricCard { valueName:"prbsBitErrors"; caption:qsTr("Bit errors"); counter:panel.counters[1] }
            MetricCard { valueName:"prbsBer"; caption:qsTr("Bit error ratio"); emptyValue:qsTr("Unavailable"); counter:panel.counters[2] }
            MetricCard { valueName:"prbsCoverage"; caption:""; counter:panel.counters[3]; visible:!!counter }
        }
        GridLayout {
            Layout.fillWidth: true; columns: width >= panel.compactWidth ? 2 : 1
            columnSpacing: panel.sectionSpacing; rowSpacing: panel.sectionSpacing
            ColumnLayout {
                Layout.fillWidth: true; Layout.preferredWidth: 1; Layout.alignment: Qt.AlignTop
                CountBarChart {
                    objectName: "verificationRecovery"
                    Layout.fillWidth: true; Layout.preferredHeight: panel.chartHeight
                    theme: panel.theme; heading: panel.view.recovery_heading || qsTr("Recovery")
                    horizontal: true; chart: panel.view.recovery || ({points:[]})
                    descriptionText: chart.description || ""; emptyText: qsTr("Recovery results unavailable.")
                }
                Label { objectName:"prbsRecoveryScope"; Layout.fillWidth:true; wrapMode:Text.Wrap; color:panel.theme.muted; text:panel.view.recovery_scope || "" }
            }
            ColumnLayout {
                Layout.fillWidth: true; Layout.preferredWidth: 1; Layout.alignment: Qt.AlignTop
                CountBarChart {
                    objectName: "verificationWordErrors"
                    Layout.fillWidth: true; Layout.preferredHeight: panel.chartHeight
                    theme: panel.theme; heading: panel.view.error_heading || qsTr("Bit errors")
                    chart: panel.view.word_errors || ({points:[]}); descriptionText: chart.description || ""
                    categoryAxisLabel: panel.view.error_axis || ""; zeroMessage: qsTr("Zero errors in shown comparisons")
                    emptyText: qsTr("No comparisons with tested bits to display.")
                }
                Label { objectName:"prbsErrorScope"; Layout.fillWidth:true; wrapMode:Text.Wrap; color:panel.theme.muted; text:panel.view.error_scope || "" }
            }
        }
        Label {
            objectName: panel.summaryName; text: panel.view.summary || panel.absentSummary; visible: text.length > 0; color: panel.theme.text
            Layout.fillWidth: true; wrapMode: Text.Wrap
        }
        Repeater {
            model: panel.view.rows || []
            delegate: ConfigurationRow {
                id: detail
                required property var modelData
                theme: panel.theme; parameter: modelData.label
                Label {
                    text: detail.modelData.value; color: panel.theme.text; textFormat: Text.PlainText
                    verticalAlignment: Text.AlignVCenter; wrapMode: Text.WrapAnywhere
                }
            }
        }
    }
}
