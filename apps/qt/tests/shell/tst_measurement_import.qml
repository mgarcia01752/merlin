/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Window
import QtTest
import "../fixtures"
import "../../qml/shared/theme"
import "../../qml/shell"

Item {
    id: page
    width: 840
    height: 600
    PresentationBudget { id: budget; maximumViews: 4; maximumOpen: 1; maximumBytes: 16000; maximumEntries: 180 }
    Theme { id: testTheme; presentationBackendFactory: budget.createAdapter }
    MeasurementDropArea {
        id: area
        anchors.fill: parent
        theme: testTheme
        direction: "downstream"
        available: true
        blank: true
    }
    TestCase {
        name: "MeasurementImport"
        when: windowShown
        readonly property var incompatible: ({
            file: "other modem.bin", kind: "DownstreamRxmer", kindLabel: "Downstream RxMER", stage: "Rejected",
            issue: {category: "Incompatible measurements", field: "cm_mac",
                explanation: "The captures identify different cable modems.",
                accepted: "02:00:00:00:00:01", incoming: "02:00:00:00:00:02"}
        })
        readonly property var corrupt: ({
            file: "broken.bin", stage: "Rejected",
            issue: {category: "Unsupported format", field: "format", explanation: "Unrecognized input."}
        })
        function findText(root, value) {
            if (root.visible && root.text === value) return root
            for (const child of root.children ?? []) {
                const found = findText(child, value)
                if (found) return found
            }
            return null
        }
        function test_drop_hint_switches_with_direction() {
            page.Window.window.width = 960 // Workbench minimum width.
            area.direction = "upstream"
            const upstreamHint = findText(area, "UCD, CMTS RxMER or CM Pre-Equalization / Update")
            verify(upstreamHint)
            tryCompare(upstreamHint, "truncated", false)
            area.direction = "downstream"
            const downstreamHint = findText(area, "Modulation Profile, CM RxMER or DS Channel Estimation")
            verify(downstreamHint)
            tryCompare(downstreamHint, "truncated", false)
        }
        function test_batch_data() {
            return [{tag: "dark-wide", width: 840, dark: true}, {tag: "light-narrow", width: 365, dark: false}]
        }
        function test_batch(data) {
            testTheme.dark = data.dark
            page.Window.window.width = data.width
            area.report("downstream", [{stage: "Accepted", file: "baseline.bin", kind: "Profile"},
                                      incompatible, corrupt])
            const popup = findChild(area, "pnmDropError")
            verify(popup)
            tryCompare(popup, "opened", true)
            tryVerify(() => popup.width <= data.width)
            const body = popup.contentItem
            for (const value of [incompatible.file, incompatible.kindLabel, "cm_mac", incompatible.issue.accepted,
                                incompatible.issue.incoming, "1 accepted · Rejected file 1 of 2"]) {
                verify(findText(body, value), value)
            }
            const first = findText(body, incompatible.issue.accepted).mapToItem(null, 0, 0)
            const second = findText(body, incompatible.issue.incoming).mapToItem(null, 0, 0)
            verify(first.x < second.x)
            compare(Math.round(first.y), Math.round(second.y))
            const remove = findText(popup.footer, "Remove Dropped File")
            verify(remove)
            mouseClick(remove)
            compare(area.failureIndex, 1)
            verify(findText(body, "broken.bin"))
            verify(!findText(body, "In Workbench"))
            verify(!findText(body, "Measurement"))
            verify(findText(body, "1 accepted · Rejected file 2 of 2"))
            const cancel = findText(popup.footer, "Cancel")
            const position = cancel.mapToItem(null, cancel.width / 2, cancel.height / 2)
            verify(position.x < page.Window.window.width && position.y < page.Window.window.height, JSON.stringify([position.x, position.y, page.Window.window.width, page.Window.window.height, popup.x, popup.y, popup.width, popup.height, popup.footer.width, popup.footer.height]))
            mouseClick(cancel)
            tryCompare(popup, "visible", false)
        }
    }
}
