/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: charts
    required property var theme
    required property var timing
    property bool wizardView: false
    readonly property var windowData: timing.window || ({})
    spacing:10
    Label { objectName:"symbolTimingSource";visible:!charts.wizardView;text:charts.timing.source || "No timing configuration";color:charts.theme.accent;font.bold:true }
    Label {visible:!charts.wizardView;text:charts.timing.overview || charts.timing.error || "";color:charts.theme.muted;Layout.fillWidth:true;wrapMode:Text.WordWrap}
    RowLayout {
        spacing:18
        Label {text:"━ Symbol 1";color:charts.theme.accent}
        Label {text:"┄ Symbol 2";color:charts.theme.statusAttention}
        Label {text:"·· Overlap sum";color:charts.theme.txScatteredPilot}
        Item {Layout.fillWidth:true}
    }
    Label {text:"Full duration · shared time scale";color:charts.theme.text;font.bold:true}
    SymbolTimingPlot {objectName:"symbolTimingOverview";theme:charts.theme;graph:charts.windowData.overview || ({});Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:100}
    Label {text:charts.wizardView && Number.isFinite(charts.timing.guard_us) ? qsTr("CP and usable guard · %1 µs").arg(charts.timing.guard_us.toFixed(3)) : "CP and usable guard · enlarged";color:charts.theme.text;font.bold:true}
    SymbolTimingPlot {objectName:"symbolTimingOverlap";theme:charts.theme;graph:charts.windowData.detail || ({});detail:true;Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:100}
    Label {visible:!charts.wizardView;text:charts.windowData.overlap_label || "";color:charts.theme.muted;Layout.fillWidth:true;wrapMode:Text.WordWrap}
}
