/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls

ConfigurationRow {
    id: header
    parameter: qsTr("Parameter")
    unit: qsTr("Unit")
    heading: true
    Label {
        text: qsTr("Value")
        color: header.theme.text
        font.bold: true
        leftPadding: header.cellMargin
        verticalAlignment: Text.AlignVCenter
    }
}
