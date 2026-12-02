/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

QtObject {
    required property var theme
    readonly property var colors: ({
        data: theme.qamData, complementary: theme.txScatteredPilot, known_pilot: theme.txPlc,
        zero_loaded: theme.statusAttention, excluded: theme.statusError,
        unused: theme.muted, unallocated: theme.line
    })
}
