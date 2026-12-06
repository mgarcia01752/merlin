/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

Row {
    id: light
    required property var theme
    required property string roleLabel
    readonly property bool lit: visible && pulse.running
    // Repeated checkpoints can produce at most two flashes per second.
    readonly property int pulseDurationMs: 200
    readonly property int minimumPulsePeriodMs: 500
    property bool synchronizeNext: false
    spacing: 4
    layoutDirection: Qt.RightToLeft
    Accessible.ignored: true

    /** Release visual activity immediately when the block or its owner is unavailable. */
    function clear() {
        pulse.stop()
        cooldown.stop()
    }
    onVisibleChanged: {
        clear()
        synchronizeNext = true
    }

    /** Compare two consecutive admitted worker checkpoints without retaining either one. */
    function observe(previous, current) {
        if (!visible || !current || !current.running) {
            clear()
            return
        }
        const same = previous && previous.session === current.session
            && previous.generation === current.generation && previous.run === current.run
            && previous.profile === current.profile
        if (!same) clear()
        const count = roleLabel === "TX" ? current.tx : current.rx
        const before = same ? (roleLabel === "TX" ? previous.tx : previous.rx) : "0"
        if (synchronizeNext || (same && !previous.running) || count == null || before == null) {
            synchronizeNext = false
            clear()
            return
        }
        // Rust supplies canonical ASCII decimals; equal-length lexical order is exact for u64.
        if (!cooldown.running && (count.length > before.length
                || (count.length === before.length && count > before))) {
            pulse.start()
            cooldown.start()
        }
    }
    Timer { id: pulse; interval: light.pulseDurationMs }
    Timer { id: cooldown; interval: light.minimumPulsePeriodMs }
    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        width: 10; height: width; radius: width / 2
        color: light.lit ? light.theme.accent : light.theme.panel
        border.color: light.lit ? light.theme.accent : light.theme.muted
    }
    Text {
        text: light.roleLabel
        color: light.lit ? light.theme.accent : light.theme.muted
        font.pixelSize: 11
        font.weight: Font.DemiBold
    }
}
