// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
.pragma library

// Both the viewport and the profile begin on backend-supplied physical carriers.
function aligned(view, inventory) {
    return view.overlay_compatible !== false && inventory && view.count > 0 && Number.isInteger(view.first_hz)
        && (view.spacing_hz === inventory.spacing_hz || view.count === 1)
        && view.first_hz === inventory.origin_hz + view.first_bin * inventory.spacing_hz
}
function levels(controls) {
    if (!controls || !controls.inventory) return []
    return Object.values(controls.inventory.categories || {}).filter(entry => entry.bits !== undefined)
        .sort((a,b) => a.bits-b.bits)
}
function draw(ctx, view, controls, categories, left, top, width, height) {
    if (!controls || !aligned(view, controls.inventory) || !categories.length) return
    const inventory = controls.inventory
    const position = index => top + height * (1 - (index + 0.5) / categories.length)
    ctx.textAlign = "left"
    ctx.fillStyle = controls.theme.muted
    for (let index = 0; index < categories.length; ++index)
        ctx.fillText(categories[index].label, left + width + 5, position(index) + 3)
    const axis = {}
    for (let index = 0; index < categories.length; ++index) axis[categories[index].bits] = position(index)
    const step = width / Math.max(1, view.count - 1)
    for (const row of controls.profiles) {
        if (!controls.selected(row.id)) continue
        ctx.lineWidth = 1.5
        ctx.strokeStyle = controls.traceColor(row.id)
        ctx.setLineDash(row.id % 2 ? [5,2] : [])
        ctx.beginPath()
        let previous = null
        for (let offset = 0; offset < view.count; ++offset) {
            const mark = row.bins[view.first_bin + offset - inventory.first_bin]
            const y = axis[inventory.categories[mark]?.bits]
            if (y === undefined) { previous = null; continue }
            const lo = left + Math.max(0,(offset-0.5)*step)
            const hi = view.count === 1 ? left+width : left+Math.min(width,(offset+0.5)*step)
            if (previous === null) ctx.moveTo(lo,y)
            else if (previous !== y) ctx.lineTo(lo,y)
            ctx.lineTo(hi,y)
            previous = y
        }
        ctx.stroke()
    }
    ctx.setLineDash([])
}
function inspect(view, controls, offset) {
    if (!controls || !aligned(view, controls.inventory)) return ""
    const bin = view.first_bin + offset
    const inventory = controls.inventory
    let text = "Carrier " + bin + " · " + ((view.first_hz + offset*inventory.spacing_hz)/1000000).toFixed(4) + " MHz"
    const original = view.original_db ? view.original_db[offset] : view.comparison?.[offset]?.rxmer_db
    const designed = view.designed_db ? view.designed_db[offset] : view.points?.[offset]?.rxmer_db
    const db = value => Number.isFinite(value) ? value.toFixed(2) + " dB" : "unavailable"
    text += " · Original " + db(original) + " · Designed " + db(designed)
    for (const row of controls.profiles) {
        if (controls.selected(row.id))
            text += " · " + controls.prefix + " " + row.id + " " + (inventory.categories[row.bins[bin-inventory.first_bin]]?.label || "Outside coverage")
    }
    return text
}
