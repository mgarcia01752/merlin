/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/presentation"
import "../shared/theme"

ColumnLayout {
    id: history
    required property var host
    required property var theme
    required property bool active
    readonly property string session: String(host?.upstreamState?.session ?? "")
    readonly property int count: Number(host?.upstreamState?.history_count || 0)
    readonly property var result: owner.value || ({})
    readonly property var entries: result.entries || []
    readonly property var selected: result.selection || []
    readonly property var runs: result.runs || []
    readonly property var groupEntries: entries.filter(entry => entry.spacing_hz === result.group_hz)
    readonly property var groups: [...new Set(entries.map(entry => entry.spacing_hz))].sort((a, b) => a - b)
    readonly property var plotRuns: result.classification === "incompatible" ? [] : runs
    readonly property var firstCurve: plotRuns.length ? plotRuns[0] : null
    readonly property int hzPerKhz: 1000
    readonly property int hzPerMhz: 1000000
    readonly property int lineSampleWidth: 14
    readonly property int rowHeight: 42
    readonly property int minimumGraphHeight: 105
    readonly property int visibleHistoryRows: 5
    readonly property int minimumHistoryRows: 2
    readonly property int rowGap: 6
    readonly property int textSize: 12
    readonly property int headingSize: 13
    readonly property var lineColors: [theme.accent, theme.txPlc, theme.statusAttention, theme.txScatteredPilot, theme.qamNcp, theme.qamData]
    readonly property var viewport: firstCurve ? {
        start: 0, count: firstCurve.frequency_hz.length, total: firstCurve.frequency_hz.length,
        frequencies: firstCurve.frequency_hz, first_hz: firstCurve.frequency_hz[0], last_hz: firstCurve.frequency_hz[firstCurve.frequency_hz.length - 1],
        points: firstCurve.mer_db, reference: firstCurve.reference_db, spans:[]
    } : {start:0, count:0, total:0, frequencies:[], points:[], reference:[], spans:[]}
    readonly property bool hasRf: !!firstCurve && firstCurve.frequency_hz.some(value => value !== null)
    readonly property bool hasMeasured: hasRf && plotRuns.some(run => run.mer_db.some(value => value !== null) || run.zero_error_hz?.length)
    readonly property bool hasFloors: hasRf && plotRuns.some(run => run.shannon_spans?.length)
    readonly property bool hasReference: hasRf && viewport.reference.some(value => value !== null)
    property alias showReference: reference.checked
    readonly property alias resultsList: table
    spacing: rowGap

    PresentationOwner { id: owner; theme: history.theme }
    OfdmaLoadingPalette { id: loading; theme: history.theme }

    function idOf(entry) { return {session_id:entry.session_id, run_token:entry.run_token} }
    function same(a,b) { return a.session_id === b.session_id && a.run_token === b.run_token }
    function lineColor(entry) {
        const index = entries.findIndex(item => same(item, entry))
        return lineColors[Math.max(0, index) % lineColors.length]
    }
    function display(value) { return value == null ? "N/A" : String(value) }
    function decimal(value) {
        if (value == null) return "N/A"
        if (Number(value) === 0) return "0"
        return Number(value).toPrecision(3)
    }
    function modulation(entry) { return entry.loading?.map(index => loading.modulation(index)).join(" / ") || "N/A" }
    function feedback(message) {
        if (host && typeof host.errorReported === "function") host.errorReported(String(message))
    }
    function query(action, ids) {
        if (!active || !session || !host?.upstreamBackend) return null
        try {
            const response = JSON.parse(host.upstreamBackend.iuc_history(action, JSON.stringify({session_id:session, selection:ids})))
            if (response.error) {
                feedback(response.error)
                return null
            }
            return response
        } catch (error) {
            feedback(error.message)
            return null
        }
    }
    function adopt(response, ids, spacing) {
        if (!response) return false
        response.selection = ids
        response.group_hz = spacing
        if (!owner.replace(response)) {
            feedback(owner.message)
            return false
        }
        return true
    }
    function select(ids, spacing) {
        const response = query(ids.length ? "compare" : "list", ids)
        return adopt(response, ids, spacing)
    }
    function load(spacing, selectAll) {
        const listing = query("list", [])
        if (!listing) return
        const available = listing.entries || []
        if (!available.some(entry => entry.spacing_hz === spacing)) spacing = available[0]?.spacing_hz ?? 0
        const group = available.filter(entry => entry.spacing_hz === spacing)
        const ids = group.filter(entry => selectAll || selected.some(key => same(entry, key))).map(idOf)
        if (ids.length) select(ids, spacing)
        else adopt(listing, [], spacing)
    }
    function toggle(entry) {
        const active = selected.some(item => same(item, entry))
        const next = active ? selected.filter(item => !same(item, entry)) : [...selected, idOf(entry)]
        select(next, result.group_hz)
    }
    function removeEntry(entry) {
        const response = query("remove", [idOf(entry)])
        if (!response) return
        const spacing = result.group_hz
        const remaining = selected.filter(key => !same(key, entry))
        // Release the removed projection even if a subsequent view admission fails.
        owner.clear()
        adopt(response, [], spacing)
        if (remaining.length) select(remaining, spacing)
    }
    function clearHistory() {
        const response = query("clear", [])
        if (response) {
            owner.clear()
            adopt(response, [], 0)
        }
    }
    onActiveChanged: {
        if (active) load(0, true)
        else { owner.clear(); reference.checked = false }
    }
    onSessionChanged: {
        owner.clear()
        if (active) load(0, true)
    }
    onCountChanged: {
        if (active && count !== entries.length) load(result.group_hz, !entries.length)
    }
    Component.onDestruction: if (owner) owner.clear()

    component Cell: Label {
        font.pixelSize: history.textSize
        color: history.theme.text
        textFormat: Text.PlainText
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        ToolTip.visible: truncated && hover.hovered
        ToolTip.text: text
        ToolTip.delay: history.theme.tooltipDelayMs
        HoverHandler { id: hover }
    }
    RowLayout {
        Layout.fillWidth: true
        Label { text: "Subcarrier spacing"; color: history.theme.muted }
        ComboBox {
            id: groupSelector
            objectName: "iucHistorySpacing"
            model: history.groups
            currentIndex: history.groups.indexOf(history.result.group_hz)
            displayText: currentIndex < 0 ? "—" : history.result.group_hz / history.hzPerKhz + " kHz"
            textRole: ""
            delegate: ItemDelegate {
                required property var modelData
                text: modelData / history.hzPerKhz + " kHz"
                width: groupSelector.width
            }
            ThemePalette { targetControl: groupSelector; theme: history.theme }
            onActivated: index => history.load(history.groups[index], true)
        }
        Label { text: history.selected.length + " selected / " + history.entries.length + " retained"; color: history.theme.muted }
        Item { Layout.fillWidth: true }
        CheckBox { id: floors; text: "Shannon minimum"; checked: true; enabled: history.hasFloors; palette.windowText: history.theme.text }
        CheckBox {
            id: reference
            text: "Configured RxMER"
            enabled: history.hasReference
            palette.windowText: history.theme.muted
        }
        WorkbenchActionButton {
            text: "Clear history"
            compact: true
            theme: history.theme
            enabled: history.entries.length > 0
            onClicked: confirmClear.openChecked()
        }
    }
    Label {
        objectName: "iucHistoryCompatibility"
        Layout.fillWidth: true
        color: history.result.classification === "compatible" ? history.theme.accent : history.theme.statusAttention
        text: history.result.classification
              ? String(history.result.classification).toUpperCase() + (history.result.reasons?.length ? "  ·  " + history.result.reasons.join(" · ") : "")
              : history.entries.length ? "Select runs to compare." : "Run an upstream simulation to retain a receiver result."
        wrapMode: Text.WordWrap
        font.pixelSize: history.textSize
    }
    RowLayout {
        Layout.fillWidth: true
        Label {
            text: "Receiver MER (dB)  ·  Equalized payload and complementary data"
            color: history.theme.text
            font.bold: true
            font.pixelSize: history.headingSize
        }
        Item { Layout.fillWidth: true }
        Cell {
            visible: history.firstCurve?.first_hz != null && history.firstCurve?.last_hz != null
            text: visible ? "Scheduled RF  " + history.firstCurve.first_hz / history.hzPerMhz + "–"
                            + history.firstCurve.last_hz / history.hzPerMhz + " MHz" : ""
        }
    }
    Item {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.minimumHeight: history.minimumGraphHeight
        IucPerformancePlot {
            id: plot
            anchors.fill: parent
            visible: history.hasMeasured || history.hasReference && reference.checked || history.hasFloors && floors.checked
            showFloors: floors.checked
            viewport: history.viewport
            theme: history.theme
            loadingPalette: loading
            comparisonRuns: history.plotRuns
            comparisonColor: history.lineColor
            showReference: reference.checked && history.hasReference
        }
        Label {
            anchors.centerIn: parent
            visible: !plot.visible
            color: history.theme.muted
            text: history.result.classification === "incompatible" ? "Overlay unavailable for this selection."
                  : !history.hasRf && history.selected.length ? "No physical RF coordinates available."
                  : "No measured carrier MER available for this selection."
        }
    }
    // These columns use the same width fractions in the heading and each run.
    readonly property var columnWeights: [0.20, 0.18, 0.12, 0.17, 0.18, 0.15]
    readonly property int removeWidth: 34
    function cellWidth(index) { return Math.floor((width - removeWidth) * columnWeights[index]) }
    Row {
        Layout.fillWidth: true
        Repeater {
            model: ["IUC / QAM\nRun · Status", "Codewords\nTotal/Clean/CCW/UFEC", "LDPC iterations\nMean / Max", "Errors / Compared\nPost-FEC BER", "Source bits\nReq. / Unverified", "Grants/Frames/Sym.\nDuration (ns)"]
            Cell {
                required property string modelData
                required property int index
                width: history.cellWidth(index)
                text: modelData
                clip: true
                rightPadding: history.rowGap
                fontSizeMode: Text.HorizontalFit
                minimumPixelSize: history.textSize - 1
                color: history.theme.accent
                font.bold: true
            }
        }
    }
    ListView {
        id: table
        objectName: "iucHistoryRuns"
        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(contentHeight, history.rowHeight * history.visibleHistoryRows)
        Layout.minimumHeight: Math.min(contentHeight, history.rowHeight * history.minimumHistoryRows)
        clip: true
        model: history.groupEntries
        ScrollBar.vertical: ScrollBar {}
        delegate: Rectangle {
            id: row
            required property var modelData
            required property int index
            width: table.width
            height: history.rowHeight
            color: index % 2 ? history.theme.background : history.theme.panel
            readonly property var metrics: history.runs.find(entry => history.same(entry, modelData))
            readonly property var fec: metrics?.fec
            Row {
                anchors.fill: parent
                Row {
                    width: history.cellWidth(0)
                    height: row.height
                    Rectangle {
                        width: history.lineSampleWidth
                        height: 2
                        color: history.lineColor(row.modelData)
                        anchors.verticalCenter: parent.verticalCenter
                    }
                    CheckBox {
                        width: parent.width - history.lineSampleWidth
                        height: row.height
                        objectName: "iucHistorySelect" + row.modelData.run_token
                        text: "IUC " + row.modelData.iuc + " · " + history.modulation(row.modelData) + "\nRun " + row.modelData.run_id + " · " + row.modelData.run_status
                        font.pixelSize: history.textSize
                        checked: history.selected.some(key => history.same(key, row.modelData))
                        palette.windowText: history.lineColor(row.modelData)
                        ToolTip.visible: hovered
                        ToolTip.delay: history.theme.tooltipDelayMs
                        ToolTip.text: "Session " + row.modelData.session_id + " · Application run " + row.modelData.run_token
                            + " · Configuration " + history.display(row.modelData.configuration_generation)
                        onClicked: history.toggle(row.modelData)
                    }
                }
                Cell {
                    width: history.cellWidth(1); height: row.height
                    text: row.fec ? [row.fec.total_cw,row.fec.clean_cw,row.fec.ccw,row.fec.ufec].map(history.display).join(" / ") : "—"
                }
                Cell {
                    width: history.cellWidth(2); height: row.height
                    text: row.fec ? history.decimal(row.fec.mean_iterations) + " / " + history.display(row.fec.maximum_iterations) : "—"
                }
                Cell {
                    width: history.cellWidth(3); height: row.height
                    text: row.metrics ? history.display(row.metrics.bit_errors) + " / " + history.display(row.metrics.compared_bits) + "\n" + history.decimal(row.metrics.ber) : "—"
                }
                Cell {
                    width: history.cellWidth(4); height: row.height
                    text: row.metrics ? history.display(row.metrics.requested_bits) + " / " + history.display(row.metrics.unverified_bits) : "—"
                }
                Cell {
                    width: history.cellWidth(5); height: row.height
                    text: row.metrics ? [row.metrics.grants,row.metrics.frames,row.metrics.symbols].map(history.display).join(" / ") + "\n" + history.display(row.metrics.duration_ns) : "—"
                }
                WorkbenchActionButton {
                    text: "×"
                    width: history.removeWidth; height: row.height
                    compact: true
                    theme: history.theme
                    Accessible.name: "Remove run " + row.modelData.run_token
                    ToolTip.text: Accessible.name
                    ToolTip.visible: hovered
                    onClicked: history.removeEntry(row.modelData)
                }
            }
        }
    }
    WorkbenchDialog {
        id: confirmClear
        title: "Clear all retained IUC runs?"
        theme: history.theme
        parent: Overlay.overlay
        anchors.centerIn: parent
        modal: true
        standardButtons: Dialog.Yes | Dialog.Cancel
        onAccepted: history.clearHistory()
    }
}
