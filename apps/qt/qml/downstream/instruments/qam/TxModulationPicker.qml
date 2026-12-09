/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

RowLayout {
    id: picker
    required property var theme
    required property var observation
    signal picked(int order)
    readonly property var orders: observation.data_orders || []
    visible: orders.length > 0
    Label { text: qsTr("Data QAM"); color: picker.theme.text }
    ComboBox {
        id: choices
        objectName: "txDataQamOrder"
        model: [qsTr("All")].concat(picker.orders.map(order => qsTr("%1-QAM").arg(order)))
        readonly property int acceptedIndex: picker.orders.indexOf(picker.observation.selected_order) + 1
        currentIndex: acceptedIndex
        Accessible.name: qsTr("Data QAM modulation")
        onActivated: index => {
            picker.picked(index === 0 ? 0 : picker.orders[index - 1])
            currentIndex = Qt.binding(() => choices.acceptedIndex)
        }
    }
}
