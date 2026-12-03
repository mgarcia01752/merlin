/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
.pragma library

// Look through visual children, including Dialog chrome and footer outside contentItem.
function item(root, name) {
    const pending = [root]
    while (pending.length) {
        const child = pending.pop()
        if (child && child.objectName === name) return child
        for (const descendant of (child && child.children) || []) pending.push(descendant)
    }
    return null
}

function popupItem(popup, name) {
    return popup && popup.contentItem ? item(popup.contentItem.parent, name) : null
}

function click(button, name) {
    if (!button || !button.visible || !button.enabled) throw new Error(name + " unavailable")
    button.clicked()
}

function select(control, index) {
    if (!control || !control.enabled || index < 0 || index >= control.count)
        throw new Error("Unavailable option " + index)
    control.currentIndex = index
    control.activated(index)
}

function enterPayload(panel, value, unit) {
    select(panel.modeField, panel.modeField.find("Payload"))
    const unitIndex = Array.from(panel.unitField.model).findIndex(label => label.toLowerCase() === unit.toLowerCase())
    select(panel.unitField, unitIndex)
    panel.amountInput.text = String(value)
    panel.amountInput.textEdited()
}

function openSetup(controls) {
    click(item(controls, "upstreamSimulationSetup"), "Simulation Setup")
}

function setupAction(controls, name) {
    click(popupItem(controls.setupPopup, name), name)
}

function openProgress(controls, upstream) {
    if (upstream) click(item(controls, "upstreamPlanProgress"), "Plan / Progress")
    else controls.executionEditor.detailsPopup.openChecked()
}
