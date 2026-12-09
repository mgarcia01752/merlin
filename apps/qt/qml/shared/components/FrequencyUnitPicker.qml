/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls

// A display unit never changes the admitted integer-Hz value or its provenance.
ComboBox {
    id: picker
    required property var theme
    required property string parameter
    property string initialUnit: "MHz"
    readonly property int kiloExponent: 3
    readonly property int decimalPlaces: currentText === "MHz" ? 2 * kiloExponent : currentText === "kHz" ? kiloExponent : 0
    readonly property int factor: Math.pow(10, decimalPlaces)
    model: ["Hz", "kHz", "MHz"]
    currentIndex: model.indexOf(initialUnit)
    Accessible.name: qsTr("%1 display unit").arg(parameter)
    Accessible.description: qsTr("Change the display unit while preserving the exact frequency.")
    ToolTip.delay: theme.tooltipDelayMs
    ToolTip.text: Accessible.description
    ToolTip.visible: hovered || visualFocus
    function display(hz) {
        if (!Number.isSafeInteger(hz) || hz < 0)
            return "";
        const whole = Math.floor(hz / factor);
        const fraction = String(hz % factor).padStart(decimalPlaces, "0").replace(/0+$/, "");
        return fraction.length ? whole + "." + fraction : String(whole);
    }
    function parse(value) {
        if (!/^\d+(?:\.\d*)?$/.test(value))
            return null;
        const parts = value.split(".");
        const fraction = (parts[1] || "").replace(/0+$/, "");
        if (fraction.length > decimalPlaces)
            return null;
        const hz = Number(parts[0]) * factor + Number(fraction.padEnd(decimalPlaces, "0"));
        return Number.isSafeInteger(hz) ? hz : null;
    }
}
