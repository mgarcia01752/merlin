/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

Item {
    id: chart
    objectName: "pilotMinislotChart"
    required property var theme
    property var grid: null
    property int selectedIndex: -1
    signal inspected(int index)
    signal hovered(int index)

    readonly property bool exactGrid: !!grid && grid.bin_width === 1
        && grid.symbol_count > 0 && grid.carrier_count > 0
        && grid.cells.length === grid.symbol_count * grid.carrier_count
    readonly property int axisFontSize: 11
    readonly property int axisGap: 5
    readonly property int leftMargin: 51
    readonly property int rightMargin: 12
    readonly property int topMargin: 8
    readonly property int bottomMargin: 35
    readonly property int maximumCellSize: 18
    readonly property int cellGap: 1
    readonly property int tickSpacingX: 28
    readonly property int tickSpacingY: 16
    readonly property int selectionStroke: 2
    readonly property int cellSize: exactGrid ? Math.max(0, Math.floor(Math.min(maximumCellSize,
        (width - leftMargin - rightMargin) / grid.symbol_count,
        (height - topMargin - bottomMargin) / grid.carrier_count))) : 0
    readonly property int matrixWidth: exactGrid ? cellSize * grid.symbol_count : 0
    readonly property int matrixHeight: exactGrid ? cellSize * grid.carrier_count : 0
    readonly property int plotX: leftMargin + Math.floor((width - leftMargin - rightMargin - matrixWidth) / 2)
    readonly property int plotY: topMargin + Math.floor((height - topMargin - bottomMargin - matrixHeight) / 2)
    readonly property var selectedCell: exactGrid && selectedIndex >= 0 && selectedIndex < grid.cells.length
        ? grid.cells[selectedIndex] : null
    activeFocusOnTab: enabled && exactGrid
    clip: true
    Accessible.role: Accessible.Chart
    Accessible.name: qsTr("Exact minislot pilot pattern")
    Accessible.description: selectedCell && selectedCell.detail
        ? qsTr("Carrier %1, frame symbol %2, %3").arg(selectedCell.physical_carrier)
            .arg(selectedCell.frame_symbol).arg(selectedCell.detail.role.replace(/_/g, " "))
        : qsTr("Use the arrow keys to inspect a cell.")

    ResourceRolePalette {
        id: roles
        theme: chart.theme
        onColorsChanged: plot.requestPaint()
    }

    /** Locate an exact reported cell by its original identifiers. Return -1 outside the observation. */
    function indexAtCoordinate(symbol, carrier) {
        if (!exactGrid) {
            return -1
        }
        return grid.cells.findIndex(cell => cell.frame_symbol === symbol && cell.physical_carrier === carrier
                                    && cell.carrier_count === 1 && !!cell.detail)
    }

    /** Map a pointer position to a reported cell, excluding chart labels and margins. */
    function indexAtPixel(x, y) {
        if (!cellSize || x < plotX || y < plotY || x >= plotX + matrixWidth || y >= plotY + matrixHeight) {
            return -1
        }
        return indexAtCoordinate(grid.first_symbol + Math.floor((x - plotX) / cellSize),
            grid.first_carrier + grid.carrier_count - 1 - Math.floor((y - plotY) / cellSize))
    }

    /** Convert an authoritative frame symbol to the left of its on-screen column. */
    function columnLeft(symbol) {
        return plotX + (symbol - grid.first_symbol) * cellSize
    }

    /** Convert an authoritative physical carrier to the top of its on-screen row. */
    function rowTop(carrier) {
        return plotY + (grid.first_carrier + grid.carrier_count - 1 - carrier) * cellSize
    }

    Keys.onPressed: function(event) {
        if (!exactGrid) {
            return
        }
        let symbol = selectedCell ? selectedCell.frame_symbol : grid.first_symbol
        let carrier = selectedCell ? selectedCell.physical_carrier : grid.first_carrier
        const step = selectedCell ? 1 : 0
        switch (event.key) {
        case Qt.Key_Left:
            symbol -= step
            break
        case Qt.Key_Right:
            symbol += step
            break
        case Qt.Key_Down:
            carrier -= step
            break
        case Qt.Key_Up:
            carrier += step
            break
        case Qt.Key_Home:
            symbol = grid.first_symbol
            carrier = grid.first_carrier
            break
        case Qt.Key_End:
            symbol = grid.first_symbol + grid.symbol_count - 1
            carrier = grid.first_carrier + grid.carrier_count - 1
            break
        case Qt.Key_Return:
        case Qt.Key_Enter:
            break
        default:
            return
        }
        event.accepted = true
        const index = indexAtCoordinate(symbol, carrier)
        if (index >= 0) {
            inspected(index)
        }
    }

    onGridChanged: plot.requestPaint()
    onSelectedIndexChanged: plot.requestPaint()
    onActiveFocusChanged: plot.requestPaint()

    Canvas {
        id: plot
        objectName: "pilotMinislotCanvas"
        anchors.fill: parent
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.clearRect(0, 0, width, height)
            if (!chart.cellSize) {
                return
            }
            ctx.save()
            ctx.fillStyle = chart.theme.panel
            ctx.fillRect(0, 0, width, height)
            for (const cell of chart.grid.cells) {
                if (cell.detail) {
                    ctx.fillStyle = roles.colors[cell.detail.role] || chart.theme.muted
                    ctx.fillRect(chart.columnLeft(cell.frame_symbol), chart.rowTop(cell.physical_carrier),
                                 chart.cellSize - chart.cellGap, chart.cellSize - chart.cellGap)
                }
            }
            if (chart.selectedCell) {
                const stroke = chart.selectionStroke
                const halfStroke = stroke / 2
                ctx.lineWidth = stroke
                ctx.strokeStyle = chart.theme.text
                ctx.strokeRect(chart.columnLeft(chart.selectedCell.frame_symbol) + halfStroke,
                               chart.rowTop(chart.selectedCell.physical_carrier) + halfStroke,
                               chart.cellSize - stroke, chart.cellSize - stroke)
            }
            ctx.font = chart.axisFontSize + "px sans-serif"
            ctx.fillStyle = chart.theme.muted
            ctx.textAlign = "center"
            ctx.textBaseline = "top"
            const xStep = Math.max(1, Math.ceil(chart.tickSpacingX / chart.cellSize))
            const lastSymbol = chart.grid.symbol_count - 1
            const tickY = chart.plotY + chart.matrixHeight + chart.axisGap
            for (let column = 0; column <= lastSymbol; ++column) {
                if (column === lastSymbol || (column % xStep === 0 && (column === 0 || lastSymbol - column >= xStep))) {
                    const symbol = chart.grid.first_symbol + column
                    ctx.fillText(String(symbol), chart.columnLeft(symbol) + chart.cellSize / 2, tickY)
                }
            }
            ctx.fillText(qsTr("Frame symbol"), chart.plotX + chart.matrixWidth / 2,
                         tickY + chart.axisFontSize + chart.axisGap)
            const yStep = Math.max(1, Math.ceil(chart.tickSpacingY / chart.cellSize))
            const lastRow = chart.grid.carrier_count - 1
            ctx.textAlign = "right"
            ctx.textBaseline = "middle"
            for (let row = 0; row <= lastRow; ++row) {
                if (row === lastRow || (row % yStep === 0 && (row === 0 || lastRow - row >= yStep))) {
                    const carrier = chart.grid.first_carrier + row
                    ctx.fillText(String(carrier), chart.plotX - chart.axisGap, chart.rowTop(carrier) + chart.cellSize / 2)
                }
            }
            ctx.translate(chart.plotX - chart.leftMargin + chart.axisFontSize / 2, chart.plotY + chart.matrixHeight / 2)
            ctx.rotate(-Math.PI / 2)
            ctx.textAlign = "center"
            ctx.fillText(qsTr("Physical carrier"), 0, 0)
            ctx.restore()
            if (chart.activeFocus) {
                ctx.lineWidth = chart.cellGap
                ctx.strokeStyle = chart.theme.accent
                ctx.strokeRect(chart.plotX - chart.cellGap, chart.plotY - chart.cellGap,
                               chart.matrixWidth + chart.cellGap, chart.matrixHeight + chart.cellGap)
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        onPositionChanged: mouse => chart.hovered(chart.indexAtPixel(mouse.x, mouse.y))
        onExited: chart.hovered(-1)
        onClicked: function(mouse) {
            const index = chart.indexAtPixel(mouse.x, mouse.y)
            if (index >= 0) {
                chart.forceActiveFocus()
                chart.inspected(index)
            }
        }
    }
}
