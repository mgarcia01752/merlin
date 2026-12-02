/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls

SpinBox {
    id: field

    required property bool textAdmitted
    property var formatAdmittedValue: function(value, locale) {
        return Number(value).toLocaleString(locale, "f", 0)
    }

    editable: textAdmitted
    enabled: textAdmitted
    textFromValue: function(value, locale) {
        return field.textAdmitted ? field.formatAdmittedValue(value, locale) : ""
    }

    // Qt caches displayText on value changes. Admission can change while
    // the accepted numeric value is still the editor's initial value.
    property Binding admittedEditorText: Binding {
        target: field.contentItem
        property: "text"
        value: field.textAdmitted ? field.textFromValue(field.value, field.locale) : ""
    }
}
