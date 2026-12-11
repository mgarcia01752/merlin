// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
.pragma library

function label(key) {
    const names = {frequency_hz: "Baseband frequency (Hz)", rf_frequency_hz: "RF frequency (Hz)",
        amplitude_db: "Amplitude (dB)", phase_radians: "Phase (rad)", re: "Real", im: "Imaginary",
        fft_len: "FFT length", requested_rbw_hz: "Requested RBW (Hz)", achieved_rbw_hz: "Achieved RBW (Hz)"}
    if (Object.prototype.hasOwnProperty.call(names, key)) return names[key]
    const words = key.replace(/_/g, " ")
    return words.charAt(0).toUpperCase() + words.slice(1)
}

// Preserve source ordering and exact string identities, including nested report fields.
function rows(value, prefix = "") {
    if (value === null || typeof value !== "object")
        return [{label: prefix, value: value == null ? "Unavailable" : String(value)}]
    const entries = Object.entries(value)
    if (!entries.length) return [{label: prefix, value: "None"}]
    const fields = []
    for (const [key, child] of entries) {
        const name = Array.isArray(value) ? "#" + (Number(key) + 1) : label(key)
        for (const field of rows(child, prefix ? prefix + " › " + name : name)) fields.push(field)
    }
    return fields
}

function describe(value) {
    return rows(value).map(row => row.label ? row.label + ": " + row.value : row.value).join("\n")
}

function inspection(point) {
    if (!point) return ""
    return [point.readout, point.detail === undefined ? "" : describe(point.detail)].filter(Boolean).join("\n")
}
