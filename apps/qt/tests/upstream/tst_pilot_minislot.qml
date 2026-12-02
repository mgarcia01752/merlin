/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtTest
import "../../qml/shared/theme"
import "../../qml/upstream"

Item {
    id: window
    width: 380
    height: 190
    Theme { id: colors }
    PilotMinislotChart {
        id: chart
        anchors.fill: parent
        theme: colors
        onInspected: index => selectedIndex = index
    }
    SignalSpy { id: inspected; target: chart; signalName: "inspected" }
    SignalSpy { id: hovered; target: chart; signalName: "hovered" }

    TestCase {
        name: "ExactPilotMinislot"
        when: windowShown

        // Presentation-only fixture. The supplied role sequence deliberately
        // bears no relationship to any scientific pilot pattern.
        function snapshot(symbols, carriers) {
            const firstSymbol = 0
            const firstCarrier = 256
            const roles = ["known_pilot", "complementary", "data", "zero_loaded", "excluded", "unused", "unallocated"]
            const cells = []
            for (let symbol = firstSymbol; symbol < firstSymbol + symbols; ++symbol) {
                for (let carrier = firstCarrier; carrier < firstCarrier + carriers; ++carrier) {
                    cells.push({frame_symbol: symbol, physical_carrier: carrier, carrier_count: 1,
                                detail: {role: roles[cells.length % roles.length]}})
                }
            }
            return {symbol_count: symbols, carrier_count: carriers, first_symbol: firstSymbol,
                    first_carrier: firstCarrier, bin_width: 1, cells: cells}
        }

        function init() {
            colors.dark = true
            chart.grid = snapshot(6, 8)
            chart.selectedIndex = -1
            inspected.clear()
            hovered.clear()
        }

        function test_fits_square_cells_data() {
            return [{tag: "50kHz long", symbols: 36, carriers: 8},
                    {tag: "25kHz long", symbols: 18, carriers: 16},
                    {tag: "25kHz short", symbols: 6, carriers: 16},
                    {tag: "one-carrier hole", symbols: 6, carriers: 1}]
        }

        function test_fits_square_cells(data) {
            chart.grid = snapshot(data.symbols, data.carriers)
            verify(chart.cellSize > chart.cellGap)
            compare(chart.matrixWidth / data.symbols, chart.matrixHeight / data.carriers)
            verify(chart.plotX >= chart.leftMargin && chart.plotY >= chart.topMargin)
            verify(chart.plotX + chart.matrixWidth <= window.width - chart.rightMargin)
            verify(chart.plotY + chart.matrixHeight <= window.height - chart.bottomMargin)
            for (let index = 0; index < chart.grid.cells.length; ++index) {
                const cell = chart.grid.cells[index]
                compare(chart.indexAtPixel(chart.columnLeft(cell.frame_symbol) + chart.cellSize / 2,
                                          chart.rowTop(cell.physical_carrier) + chart.cellSize / 2), index)
            }
            compare(chart.indexAtPixel(chart.plotX + chart.matrixWidth, chart.plotY), -1)
        }

        function test_pointer_keyboard_accessibility_and_focus() {
            const left = chart.columnLeft(chart.grid.first_symbol) + chart.cellSize / 2
            const low = chart.rowTop(chart.grid.first_carrier) + chart.cellSize / 2
            mouseMove(chart, left, low)
            tryVerify(() => hovered.count > 0)
            compare(hovered.signalArguments[hovered.count - 1][0], 0)
            mouseClick(chart, left, low)
            tryCompare(chart, "selectedIndex", 0)
            verify(chart.activeFocus)
            keyClick(Qt.Key_Up)
            compare(chart.selectedIndex, 1)
            keyClick(Qt.Key_Right)
            compare(chart.selectedIndex, chart.grid.carrier_count + 1)
            verify(chart.Accessible.description.includes("Carrier 257"))
            verify(chart.Accessible.description.includes("frame symbol 1"))
            keyClick(Qt.Key_End)
            compare(chart.selectedIndex, chart.grid.cells.length - 1)
            keyClick(Qt.Key_Home)
            compare(chart.selectedIndex, 0)
            const count = inspected.count
            keyClick(Qt.Key_Left)
            compare(inspected.count, count)
            mouseMove(chart, 0, 0)
            tryVerify(() => hovered.count > 0 && hovered.signalArguments[hovered.count - 1][0] === -1)
        }

        function test_colors_render_exact_reported_roles_in_both_themes() {
            const canvas = findChild(chart, "pilotMinislotCanvas")
            verify(canvas)
            const expected = ["txPlc", "txScatteredPilot", "qamData", "statusAttention", "statusError", "muted", "line"]
            for (const dark of [true, false]) {
                colors.dark = dark
                for (let index = 0; index < expected.length; ++index) {
                    const cell = chart.grid.cells[index]
                    const x = chart.columnLeft(cell.frame_symbol) + Math.floor(chart.cellSize / 2)
                    const y = chart.rowTop(cell.physical_carrier) + Math.floor(chart.cellSize / 2)
                    tryVerify(() => Qt.colorEqual(grabImage(canvas).pixel(x, y), colors[expected[index]]))
                }
                chart.selectedIndex = 0
                const selected = chart.grid.cells[0]
                const left = chart.columnLeft(selected.frame_symbol)
                const middle = chart.rowTop(selected.physical_carrier) + Math.floor(chart.cellSize / 2)
                tryVerify(() => Qt.colorEqual(grabImage(canvas).pixel(left, middle), colors.text))
                chart.selectedIndex = -1
            }
        }

        function test_aggregated_and_absent_snapshots_do_not_supply_exact_cells() {
            const grid = snapshot(6, 8)
            grid.bin_width = 2
            chart.grid = grid
            verify(!chart.exactGrid)
            chart.grid = null
            verify(!chart.exactGrid)
            compare(chart.indexAtPixel(chart.plotX, chart.plotY), -1)
            mouseClick(chart, 10, 10)
            compare(inspected.count, 0)
        }
    }
}
