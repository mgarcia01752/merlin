/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"

ColumnLayout {
    id: view
    required property var theme
    required property var workspaceSnapshot
    required property bool interactive
    signal projectionRequested(int iuc, var selection)
    readonly property var profile: workspaceSnapshot ? workspaceSnapshot.profile : null
    readonly property var grid: workspaceSnapshot ? workspaceSnapshot.pilot : null
    readonly property var advertised: profile ? profile.advertised_iucs : []
    readonly property int viewedIuc: workspaceSnapshot ? workspaceSnapshot.viewed_iuc : -1
    readonly property bool grantAvailable: !!workspaceSnapshot && viewedIuc === workspaceSnapshot.selected_iuc
    readonly property bool scheduled: !!grid && grid.mode === "scheduled"
    readonly property bool ready: interactive && !!grid && grid.iuc === viewedIuc
    // Each index points into the admitted workspace observation. Release it when the query changes.
    property int selectedIndex: -1
    property int detailIndex: 0
    property int hoveredDetail: -1
    readonly property var detailGrid: workspaceSnapshot ? workspaceSnapshot.pilot_detail : null
    readonly property int minislotCount: workspaceSnapshot && workspaceSnapshot.pilot_minislot_count ? workspaceSnapshot.pilot_minislot_count : 0
    readonly property var detailMinislot: workspaceSnapshot ? workspaceSnapshot.pilot_detail_minislot : null
    readonly property bool inspectingHole: !!detailGrid && detailMinislot == null
    readonly property string detailIdentity: detailGrid ? [viewedIuc,detailGrid.mode,detailGrid.frame_index,detailGrid.first_carrier,detailGrid.carrier_count].join("/") : ""
    onDetailIdentityChanged: { detailIndex=0; hoveredDetail=-1; if (plot) plot.requestPaint() }

    property int hoverIndex: -1
    property bool initialRequested: false
    readonly property string windowIdentity: grid ? [grid.configuration_generation, grid.iuc, grid.mode,
        grid.grant_id, grid.frame_index, grid.first_symbol, grid.symbol_count, grid.first_carrier, grid.carrier_count,
        grid.bin_width].join("/") : ""
    readonly property int hzPerKhz: 1000
    readonly property int previewCarriers: 32
    readonly property int zoomFactor: 2
    readonly property int gap: 8
    readonly property int smallPlotHeight: 190
    readonly property int chartLeft: 68
    readonly property int chartRight: 12
    readonly property int chartTop: 10
    readonly property int chartBottom: 36
    readonly property int tickPixels: 30
    readonly property int axisFont: 12
    readonly property int keySize: 11
    readonly property int dragThreshold: 5
    readonly property var roles: [
        {key:"known_pilot",name:"Known pilot"}, {key:"complementary",name:"Complementary pilot"},
        {key:"data",name:"Data"}, {key:"zero_loaded",name:"Zero loaded"}, {key:"excluded",name:"Excluded"},
        {key:"unused",name:"Unused"}, {key:"unallocated",name:"Unallocated"}]
    property ResourceRolePalette palette: ResourceRolePalette { theme: view.theme }
    spacing: gap
    Layout.fillWidth: true

    // Only display windows are selected here. Rust resolves groups, masks, frequencies and pilot roles.
    function request(iuc, mode, first, count, frame, symbol, symbols, detail) {
        if (!interactive || !workspaceSnapshot) return false
        const selection = {mode: mode, frame_index: frame, first_carrier: first, carrier_count: count,
                                  first_symbol: symbol, symbol_count: symbols}
        if (detail !== undefined) Object.assign(selection, detail)
        else if (detailGrid && iuc === viewedIuc && mode === grid.mode)
            selection.detail_carrier = detailGrid.first_carrier
        projectionRequested(iuc, selection)
        return true
    }
    function reset(iuc, mode) {
        // Zero counts request every physical carrier and symbol from the public API.
        return request(iuc, mode, 0, 0, 0, 0, 0, {})
    }
    function inspectDetail(selection) {
        if (!ready) return false
        return request(viewedIuc,grid.mode,grid.first_carrier,grid.carrier_count,grid.frame_index,
                       grid.first_symbol,grid.symbol_count,selection)
    }
    function openInitial() {
        if (interactive && profile && !grid && !initialRequested) {
            initialRequested = true
            reset(viewedIuc, "configured")
        }
    }
    Component.onCompleted: Qt.callLater(openInitial)
    onInteractiveChanged: if (interactive) Qt.callLater(openInitial)
    onWindowIdentityChanged: { selectedIndex = -1; hoverIndex = -1 }
    onGridChanged: plot.requestPaint()
    onSelectedIndexChanged: plot.requestPaint()
    onPaletteChanged: plot.requestPaint()
    function windowAt(first, count, symbol, symbols, frame) {
        if (!ready) return false
        const n = Math.max(1, Math.min(grid.fft_samples, count))
        const k = Math.max(1, Math.min(grid.frame_symbols, symbols))
        return request(viewedIuc, grid.mode, Math.max(0, Math.min(grid.fft_samples - n, first)), n, frame,
                       Math.max(0, Math.min(grid.frame_symbols - k, symbol)), k)
    }
    function fitChannel() { return windowAt(0, grid.fft_samples, 0, grid.frame_symbols, grid.frame_index) }
    function fitAllocation() {
        if (!ready || grid.allocation_first_carrier == null) return false
        return windowAt(grid.allocation_first_carrier, grid.allocation_last_carrier - grid.allocation_first_carrier + 1,
                        0, grid.frame_symbols, grid.frame_index)
    }
    function zoom(factor, center) {
        if (!ready) return false
        const count = Math.max(1, Math.min(grid.fft_samples, Math.round(grid.carrier_count * factor)))
        return windowAt(Math.round(center - (count - 1) / 2), count, grid.first_symbol, grid.symbol_count, grid.frame_index)
    }
    function centerCarrier() {
        const selected = ready && selectedIndex >= 0 ? grid.cells[selectedIndex] : null
        return selected ? selected.physical_carrier + (selected.carrier_count - 1) / 2 : grid.first_carrier + (grid.carrier_count - 1) / 2
    }
    function pan(direction) {
        return windowAt(grid.first_carrier + direction * Math.max(1, Math.round(grid.carrier_count / 2)),
                        grid.carrier_count, grid.first_symbol, grid.symbol_count, grid.frame_index)
    }
    function binAt(x,y) {
        if (!ready || x < chartLeft || y < chartTop || x >= chartLeft + plot.plotWidth || y >= chartTop + plot.plotHeight) return -1
        const symbol = grid.first_symbol + Math.floor((x-chartLeft) / plot.plotWidth * grid.symbol_count)
        const carrier = grid.first_carrier + grid.carrier_count - 1 - Math.floor((y-chartTop) / plot.plotHeight * grid.carrier_count)
        // Hit-test the returned rectangles. The order and occupancy of roles never come from the mouse coordinates.
        return grid.cells.findIndex(c => c.frame_symbol === symbol && carrier >= c.physical_carrier && carrier < c.physical_carrier + c.carrier_count)
    }
    function roleName(key) {
        const role = roles.find(r => r.key === key)
        return role ? role.name : key
    }
    function optional(value) { return value == null ? "—" : String(value) }
    function inspection(index, source) {
        const report = source || grid
        if (!ready || !report || index < 0 || index >= report.cells.length) return ""
        const c = report.cells[index]
        const d = c.detail
        const identity = "IUC " + report.iuc + "   ·   Symbol " + c.frame_symbol + "   ·   "
        if (!d) return identity + "Carriers " + c.physical_carrier + "–" + (c.physical_carrier + c.carrier_count - 1)
            + "   ·   " + roles.filter(r => c.counts[r.key]).map(r => r.name + " " + c.counts[r.key]).join("   ")
        return identity + "Carrier " + c.physical_carrier + "   ·   " + roleName(d.role)
            + "   ·   " + (d.frequency_hz == null ? "RF unavailable" : d.frequency_hz + " Hz")
            + "\nMinislot " + optional(d.minislot_index) + "   ·   Group index " + optional(d.modulation_group)
            + "   ·   Pattern " + optional(d.pilot_pattern) + "   ·   Group loading "
            + (d.configured_data_loading == null ? "—" : d.configured_data_loading + " bits/cell")
            + "   ·   " + (d.edge == null ? "Edge/body —" : d.edge ? "Edge minislot" : "Body minislot")
            + "   ·   Frame " + optional(report.absolute_frame) + "   ·   Grant " + optional(d.grant_id)
    }
    component Caption: Label { color: view.theme.muted; textFormat: Text.PlainText; wrapMode: Text.Wrap }
    component Action: WorkbenchActionButton { theme: view.theme; compact: true }

    Flow {
        Layout.fillWidth: true
        spacing: view.gap
        Row {
            spacing: view.gap
            Label { text: "IUC"; anchors.verticalCenter: parent.verticalCenter; color: view.theme.text }
            ComboBox {
                objectName: "pilotIuc"
                Accessible.name: "Pilot profile IUC"
                model: view.advertised
                currentIndex: view.advertised.indexOf(view.viewedIuc)
                enabled: view.interactive
                onActivated: function(index) {
                    view.reset(view.advertised[index], "configured")
                    currentIndex = Qt.binding(() => view.advertised.indexOf(view.viewedIuc))
                }
            }
        }
        Action { text: "Configured"; primary: !view.scheduled; enabled: view.ready
            onClicked: if (view.scheduled) view.request(view.viewedIuc, "configured", view.grid.first_carrier, view.grid.carrier_count, 0, 0, 0) }
        Action { text: "Scheduled"; primary: view.scheduled; enabled: view.ready && view.grantAvailable
            onClicked: if (!view.scheduled) view.request(view.viewedIuc, "scheduled", view.grid.first_carrier, view.grid.carrier_count, 0, 0, 0) }
        Row {
            spacing: view.gap
            visible: view.scheduled
            Caption { text: "Grant frame"; anchors.verticalCenter: parent.verticalCenter }
            SpinBox {
                objectName: "pilotFrame"; enabled: view.ready; from: 0
                to: view.scheduled ? view.grid.grant_frames - 1 : 0
                value: view.scheduled ? view.grid.frame_index : 0
                onValueModified: view.windowAt(view.grid.first_carrier, view.grid.carrier_count, view.grid.first_symbol, view.grid.symbol_count, value)
            }
        }
        Label {
            color: view.theme.text
            topPadding: view.gap
            text: !view.grid ? "" : (view.grid.spacing_hz / view.hzPerKhz) + " kHz   ·   "
                + (view.scheduled ? "Base grant " + view.grid.grant_id + "   ·   Absolute frame " + view.grid.absolute_frame :
                    view.grantAvailable ? "Configured profile geometry" : "Configured profile · unscheduled IUC")
        }
    }
    Flow {
        Layout.fillWidth: true; spacing: view.gap
        Action { text: "Zoom in"; enabled: view.ready && view.grid.carrier_count > 1; onClicked: view.zoom(1/view.zoomFactor, view.centerCarrier()) }
        Action { text: "Zoom out"; enabled: view.ready && view.grid.carrier_count < view.grid.fft_samples; onClicked: view.zoom(view.zoomFactor, view.centerCarrier()) }
        Action { text: "↓"; Accessible.name: "Pan to lower carriers"; enabled: view.ready && view.grid.first_carrier > 0; onClicked: view.pan(-1) }
        Action { text: "↑"; Accessible.name: "Pan to higher carriers"; enabled: view.ready && view.grid.first_carrier + view.grid.carrier_count < view.grid.fft_samples; onClicked: view.pan(1) }
        Action { text: "Fit channel"; enabled: view.ready; onClicked: view.fitChannel() }
        Action { text: "Fit allocation"; enabled: view.ready && view.grid.allocation_first_carrier != null; onClicked: view.fitAllocation() }
        Action { text: "Reset"; enabled: view.ready; onClicked: view.reset(view.viewedIuc, view.grid.mode) }
    }
    RowLayout {
        id: plots
        Layout.fillWidth: true; Layout.fillHeight: true; Layout.minimumHeight: 0; spacing: view.gap
        ColumnLayout {
            Layout.fillWidth: true; Layout.fillHeight: true; Layout.minimumWidth: 0; Layout.minimumHeight: 0
            Layout.preferredWidth: 1; Layout.horizontalStretchFactor: 1
            Label {
                Layout.fillWidth: true; color: view.theme.text; font.bold: true
                text: !view.grid ? "Physical channel" : "Physical channel   ·   " + view.grid.carrier_count + " carriers"
            }
            Caption { Layout.fillWidth: true; text: !view.grid ? "Reading the accepted configuration…" : view.grid.bin_width === 1 ?
                "Exact cells" : "Stripe widths show role counts in each carrier band." }
            Canvas {
                id: plot
                objectName: "pilotPatternCanvas"
                Layout.fillWidth: true; Layout.fillHeight: true; Layout.minimumWidth: 0; Layout.minimumHeight: 0
                implicitHeight: view.smallPlotHeight
                readonly property real plotWidth: Math.max(1, width-view.chartLeft-view.chartRight)
                readonly property real plotHeight: Math.max(1, height-view.chartTop-view.chartBottom)
                readonly property var colors: view.palette.colors
                onColorsChanged: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.fillStyle = view.theme.background; ctx.fillRect(0,0,width,height)
                    const g = view.grid
                    if (!g || !g.cells.length) return
                    const cw = plotWidth / g.symbol_count, ch = plotHeight / g.carrier_count
                    for (let i = 0; i < g.cells.length; ++i) {
                        const c = g.cells[i]
                        const x = view.chartLeft + (c.frame_symbol-g.first_symbol)*cw
                        const y = view.chartTop + plotHeight - (c.physical_carrier-g.first_carrier+c.carrier_count)*ch
                        const h = c.carrier_count*ch
                        let left = x
                        for (const r of view.roles) {
                            const count = c.counts[r.key]
                            if (!count) continue
                            const w = cw * count / c.carrier_count
                            ctx.fillStyle = colors[r.key]
                            ctx.fillRect(left,y,w,Math.max(1,h))
                            left += w
                        }
                        ctx.strokeStyle = view.theme.background; ctx.lineWidth = 1
                        if (h >= view.gap) ctx.strokeRect(x,y,cw,h)
                        if (c.detail && i > 0) {
                            const prior = g.cells[i-1]
                            if (prior.detail && prior.frame_symbol === c.frame_symbol && prior.detail.minislot_index !== c.detail.minislot_index) {
                                const groupBoundary = prior.detail.modulation_group !== c.detail.modulation_group
                                ctx.strokeStyle = groupBoundary ? view.theme.text : view.theme.muted
                                ctx.lineWidth = groupBoundary ? 2 : 1
                                ctx.beginPath(); ctx.moveTo(x,y+h); ctx.lineTo(x+cw,y+h); ctx.stroke()
                            }
                        }
                        if (i === view.selectedIndex) {
                            ctx.strokeStyle = view.theme.text; ctx.lineWidth = 2; ctx.strokeRect(x+1,y+1,cw-2,Math.max(1,h-2))
                        }
                    }
                    // Mark the selected original physical span alongside the overview axis.
                    if (view.detailGrid) {
                        const lo=Math.max(g.first_carrier,view.detailGrid.first_carrier)
                        const hi=Math.min(g.first_carrier+g.carrier_count,view.detailGrid.first_carrier+view.detailGrid.carrier_count)
                        if (hi>lo) {
                            ctx.fillStyle=view.theme.accent
                            ctx.fillRect(view.chartLeft-view.gap/2,view.chartTop+plotHeight-(hi-g.first_carrier)*ch,view.gap/2,Math.max(2,(hi-lo)*ch))
                        }
                    }
                    ctx.fillStyle = view.theme.text; ctx.font = view.axisFont + "px sans-serif"
                    ctx.textAlign = "center"
                    const skip = Math.max(1,Math.ceil(view.tickPixels/cw))
                    for (let s=0; s<g.symbol_count; s+=skip)
                        ctx.fillText(String(g.first_symbol+s),view.chartLeft+(s+0.5)*cw,height-view.chartBottom+view.axisFont+2)
                    ctx.fillText("OFDMA symbol in frame",view.chartLeft+plotWidth/2,height-4)
                    ctx.textAlign = "right"
                    const ticks = Math.max(1,Math.min(g.carrier_count-1,Math.floor(plotHeight/view.tickPixels)))
                    for (let i=0; i<=ticks; ++i) {
                        const offset = Math.round((g.carrier_count-1)*i/ticks)
                        const y = view.chartTop + plotHeight - (offset+0.5)*ch
                        ctx.fillText(String(g.first_carrier+offset),view.chartLeft-view.gap,y+view.axisFont/3)
                        if (g.carrier_count === 1) break
                    }
                    ctx.save(); ctx.translate(view.axisFont,view.chartTop+plotHeight/2); ctx.rotate(-Math.PI/2)
                    ctx.textAlign = "center"; ctx.fillText("Physical carrier",0,0); ctx.restore()
                }
                MouseArea {
                    id: pointer
                    anchors.fill: parent; hoverEnabled: true; activeFocusOnTab: true
                    Accessible.name: "OFDMA pilot cells"
                    property real startY: 0
                    onPressed: function(mouse) { forceActiveFocus(); startY=mouse.y }
                    onPositionChanged: function(mouse) { view.hoverIndex=view.binAt(mouse.x,mouse.y) }
                    onExited: view.hoverIndex=-1
                    onReleased: function(mouse) {
                        if (!view.ready) return
                        const dy = mouse.y-startY
                        if (Math.abs(dy)<view.dragThreshold) {
                            view.selectedIndex=view.binAt(mouse.x,mouse.y)
                            if (view.selectedIndex >= 0) {
                                const yFraction=(mouse.y-view.chartTop)/plot.plotHeight
                                const carrier=view.grid.first_carrier+view.grid.carrier_count-1-Math.floor(yFraction*view.grid.carrier_count)
                                view.inspectDetail({detail_carrier:carrier})
                            }
                        }
                        else view.windowAt(view.grid.first_carrier+Math.round(dy/plot.plotHeight*view.grid.carrier_count),
                                           view.grid.carrier_count,view.grid.first_symbol,view.grid.symbol_count,view.grid.frame_index)
                    }
                    onDoubleClicked: function(mouse) {
                        const index=view.binAt(mouse.x,mouse.y)
                        if (index<0) return
                        const c=view.grid.cells[index]
                        const count = Math.min(view.previewCarriers,c.carrier_count)
                        const pointed = view.grid.first_carrier+view.grid.carrier_count-1-Math.floor((mouse.y-view.chartTop)/plot.plotHeight*view.grid.carrier_count)
                        const first = Math.max(c.physical_carrier,Math.min(c.physical_carrier+c.carrier_count-count,pointed-Math.floor(count/2)))
                        view.windowAt(first,count,c.frame_symbol,1,view.grid.frame_index)
                    }
                    onWheel: function(wheel) {
                        const index=view.binAt(wheel.x,wheel.y)
                        if (index<0 || !wheel.angleDelta.y) { wheel.accepted=false; return }
                        const c=view.grid.cells[index]
                        view.zoom(wheel.angleDelta.y>0 ? 1/view.zoomFactor : view.zoomFactor,c.physical_carrier+(c.carrier_count-1)/2)
                    }
                    Keys.onUpPressed: if(view.ready) view.pan(1)
                    Keys.onDownPressed: if(view.ready) view.pan(-1)
                    Keys.onPressed: function(event) {
                        if (view.ready && event.key === Qt.Key_Home) {
                            view.fitChannel()
                            event.accepted = true
                        }
                    }
                    ToolTip.delay: view.theme.tooltipDelayMs
                    ToolTip.visible: containsMouse && view.ready && view.hoverIndex>=0
                    ToolTip.text: view.inspection(view.hoverIndex)
                }
            }
        }
        ColumnLayout {
            Layout.fillWidth: true; Layout.fillHeight: true; Layout.minimumWidth: 0; Layout.minimumHeight: 0
            Layout.preferredWidth: 1; Layout.horizontalStretchFactor: 1
            RowLayout {
                Layout.fillWidth: true
                Label { text: view.inspectingHole ? "Select minislot" : "Exact minislot"; color: view.theme.text; font.bold: true }
                SpinBox {
                    objectName: "pilotMinislotSelector"; Accessible.name: "Inspect logical minislot"
                    from: view.inspectingHole ? -1 : 0; to: Math.max(0,view.minislotCount-1); editable: true
                    enabled: view.ready && view.minislotCount > 0
                    value: view.inspectingHole ? -1 : (view.detailMinislot ?? 0)
                    textFromValue: (number, locale) => number < 0 ? "—" : Number(number).toLocaleString(locale,"f",0)
                    onValueModified: if (value >= 0) view.inspectDetail({detail_minislot:value})
                }
            }
            Caption {
                Layout.fillWidth: true
                text: !view.detailGrid ? "" : (view.inspectingHole ? "Physical carrier " + view.detailGrid.first_carrier :
                    "Carriers " + view.detailGrid.first_carrier + "–" + (view.detailGrid.first_carrier+view.detailGrid.carrier_count-1)) + "   ·   " +
                    view.detailGrid.symbol_count + " symbols" + (view.detailGrid.cells.length && view.detailGrid.cells[0].detail.pilot_pattern != null ?
                    "   ·   Pattern " + view.detailGrid.cells[0].detail.pilot_pattern : "")
            }
            PilotMinislotChart {
                id: mini; objectName: "pilotMinislotChart"
                Layout.fillWidth: true; Layout.fillHeight: true; Layout.minimumHeight: 0; Layout.minimumWidth: 0
                theme: view.theme; grid: view.detailGrid
                selectedIndex: view.detailIndex
                onInspected: index => view.detailIndex=index
                onHovered: index => view.hoveredDetail=index
                ToolTip.delay: view.theme.tooltipDelayMs
                ToolTip.visible: view.ready && view.hoveredDetail >= 0
                ToolTip.text: view.inspection(view.hoveredDetail,view.detailGrid)
            }
        }
    }
    Flow {
        Layout.fillWidth: true; spacing: view.gap * 2
        Repeater {
            model: view.roles
            delegate: Row {
                required property var modelData
                spacing: view.gap
                Rectangle { width: view.keySize; height: width; anchors.verticalCenter: parent.verticalCenter; color: view.palette.colors[parent.modelData.key]; border.color: view.theme.muted }
                Label { text: parent.modelData.name; color: view.theme.text }
            }
        }
    }
    Label {
        objectName: "pilotInspection"; Layout.fillWidth: true; color: view.theme.text; textFormat: Text.PlainText; wrapMode: Text.Wrap
        text: view.detailGrid ? view.inspection(view.hoveredDetail >= 0 ? view.hoveredDetail : view.detailIndex,view.detailGrid)
            : view.selectedIndex < 0 ? "Select a cell to inspect its physical assignment." : view.inspection(view.selectedIndex)
    }
}
