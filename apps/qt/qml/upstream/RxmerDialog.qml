/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

UpstreamDetailDialog {
    captureFamily: "rxmer"
    rxmerDesigner: true
    title: "RxMER"
    purpose: "Inspect supported CMTS-measured upstream RxMER admitted to the channel impairment model."
    referencePlane: "RxMER is a measured observation. It is not physical response H or an arbitrary correction."
    stages: []
}
