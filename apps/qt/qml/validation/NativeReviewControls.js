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
    click(item(controls, "directionSimulationSetup"), "Simulation Setup")
}

function setupAction(controls, name) {
    click(popupItem(controls.setupPopup, name), name)
}

function openProgress(controls, upstream) {
    click(item(controls, "directionPlanProgress"), "Plan / Progress")
}

// Exercise the same checked subset an engineer uses to run a single-IUC comparison.
function onlyIuc(setup, target) {
    const choices = setup.inventory.choices
    for (const row of choices) {
        const button = popupItem(setup, "transmitIuc" + row.iuc)
        if (row.available && button.checked !== (row.iuc === target)) {
            button.toggle()
            setup.checkIuc(row.iuc, button.checked)
        }
    }
}

// Single-profile scientific checkpoints explicitly select the fixture's scheduled IUC.
function readyForScheduledIuc(controls, state) {
    const inventory = state.transmit_iuc
    const code = inventory.selected
    if (controls.setupPopup.pending || state.busy) return false
    if (inventory.checked_mask === (1 << code)) return !controls.setupPopup.visible
    if (!controls.setupPopup.opened) {
        if (!controls.setupPopup.visible) openSetup(controls)
        return false
    }
    onlyIuc(controls.setupPopup, code)
    setupAction(controls, "simulationApply")
    return false
}
