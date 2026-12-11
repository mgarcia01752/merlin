// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
.pragma library

// Both the viewport and the profile begin on backend-supplied physical carriers.
function aligned(view, inventory) {
    return view.overlay_compatible !== false && inventory && view.count > 0 && Number.isInteger(view.first_hz)
        && (view.spacing_hz === inventory.spacing_hz || view.count === 1)
        && view.first_hz === inventory.origin_hz + view.first_bin * inventory.spacing_hz
}
// Restrict the scale to checked data loadings that actually intersect this RF window.
function scale(view, controls) {
    if (!controls || !aligned(view, controls.inventory) || !view.db_range) return null
    const inventory = controls.inventory
    const start = view.first_bin - inventory.first_bin
    const visibleMarks = new Set()
    for (const row of controls.profiles) {
        if (!controls.selected(row.id)) continue
        const marks = row.bins.slice(Math.max(0, start), Math.max(0, start + view.count))
        for (const mark of marks) visibleMarks.add(mark)
    }
    const levels = Array.from(visibleMarks, mark => inventory.categories[mark])
        .filter(category => Number.isFinite(category?.shannon_db))
        .sort((a,b) => a.shannon_db - b.shannon_db)
    if (!levels.length) return null
    let [low, high] = view.db_range
    low = Math.min(low, levels[0].shannon_db)
    high = Math.max(high, levels[levels.length - 1].shannon_db)
    // Fit both traces with breathing room and readable 1, 2 or 5 dB decade ticks.
    const targetIntervals = 5
    const approximate = (high - low) / targetIntervals
    const decade = Math.pow(10, Math.floor(Math.log10(approximate)))
    const step = [1,2,5,10].find(value => value * decade >= approximate) * decade
    low = Math.floor(low / step) * step
    high = Math.ceil(high / step) * step
    const ticks = []
    const intervals = Math.round((high - low) / step)
    for (let index = 0; index <= intervals; ++index)
        ticks.push({x:index / intervals, label:(high - index * step).toFixed(Math.max(0,-Math.floor(Math.log10(step))))})
    return {low:low, high:high, levels:levels, ticks:ticks}
}
function fraction(db, scale) {
    return (scale.high - db) / (scale.high - scale.low)
}
function draw(ctx, view, controls, scale, left, top, width, height) {
    if (!scale) return
    const inventory = controls.inventory
    ctx.textAlign = "left"
    ctx.fillStyle = controls.theme.muted
    let previousLabelY = Infinity
    const labelHeight = 13
    for (const level of scale.levels) {
        const y = top + height * fraction(level.shannon_db, scale)
        if (previousLabelY - y >= labelHeight) {
            ctx.fillText(level.label, left + width + 5, y + 3)
            previousLabelY = y
        }
    }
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
            const db = inventory.categories[mark]?.shannon_db
            if (!Number.isFinite(db)) { previous = null; continue }
            const y = top + height * fraction(db, scale)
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
        if (!controls.selected(row.id)) continue
        const category = inventory.categories[row.bins[bin-inventory.first_bin]]
        text += " · " + controls.prefix + " " + row.id + " " + (category?.label || "Outside coverage")
        if (Number.isFinite(category?.shannon_db)) text += " · Shannon minimum " + db(category.shannon_db)
    }
    return text
}
