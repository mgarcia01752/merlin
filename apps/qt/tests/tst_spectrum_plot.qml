/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "fixtures"
import "../qml/shared/theme"
import "../qml/shared/instruments"

// Literal screen coordinates exercise rendering only, without numerical science.
Pane {
    id: window
    width: 640
    height: 480
    visible: true
    padding: 0
    PresentationBudget { id: budget }
    Theme { id: theme; presentationBackendFactory: budget.createAdapter }
    SpectrumPlot {
        id: plot
        anchors.fill: parent
        theme: theme
        showDetails: false
    }
    TestCase {
        name: "SharedSpectrumPlot"
        when: windowShown
        readonly property int paintSettleMs: 60
        readonly property real centerFraction: 0.5

        function viewport(points) {
            return {points: points, x_ticks: [], y_ticks: [], bands: [],
                axis_label: "Original backend response (dB)", frequency_label: "Original frequency"};
        }

        function test_density_buttons_switch_axis_readout_and_keep_bin() {
            plot.viewport = Object.assign(viewport([
                {x:0, y:null, minimum_y:null, linear_y:1, linear_minimum_y:1, readout:"zero dBmV/Hz", linear_readout:"0 mV²/Hz"},
                {x:1, y:0.3, minimum_y:0.3, linear_y:0.99, linear_minimum_y:0.99, readout:"−20 dBmV/Hz", linear_readout:"0.01 mV²/Hz"}
            ]), {axis_label:"PSD (dBmV/Hz)",linear_axis_label:"PSD (mV²/Hz)",linear_y_ticks:[{y:1,label:"0"}]})
            plot.selectedIndex = 1
            verify(plot.detailsPopup.openChecked())
            tryCompare(plot.detailsPopup,"opened",true)
            const db = findChild(plot.detailsPopup.contentItem,"spectrumDbmvScale")
            const linear = findChild(plot.detailsPopup.contentItem,"spectrumLinearScale")
            tryCompare(linear,"visible",true)
            waitForRendering(linear)
            verify(db.checked)
            mouseClick(linear)
            verify(linear.checked && !db.checked)
            compare(plot.axisTitle,"PSD (mV²/Hz)")
            compare(plot.selectedReadout,"0.01 mV²/Hz")
            compare(plot.yValue(plot.selectedPoint),0.99)
            waitForRendering(db)
            mouseClick(db)
            tryCompare(db,"checked",true)
            compare(plot.selectedIndex,1)
            compare(plot.axisTitle,"PSD (dBmV/Hz)")
            compare(plot.yValue(plot.selectedPoint),0.3)
            compare(plot.selectedReadout,"−20 dBmV/Hz")
            plot.detailsPopup.close()
            plot.viewport = viewport([])
        }

        function test_details_grid_preserves_units_and_exact_identity() {
            const view = viewport([])
            view.window_calibration = {fft_bin_spacing_hz: 6250, coherent_gain: 0.5}
            plot.viewport = view
            plot.metadata = {identity: {run: "9007199254740993"}, bin_spacing_hz: 6250}
            verify(plot.detailsPopup.openChecked())
            tryCompare(plot.detailsPopup, "opened", true)
            const spacing = findChild(plot.detailsPopup.contentItem, "fft_bin_spacing_hz")
            compare(spacing.displayValue, "6250")
            compare(spacing.unit, "Hz")
            compare(findChild(plot.detailsPopup.contentItem, "identity").displayValue, "Run: 9007199254740993")
            verify(!findChild(plot.detailsPopup.contentItem, "bin_spacing_hz"))
            plot.detailsPopup.close()
            plot.metadata = ({})
            plot.viewport = viewport([])
        }

        function test_periodic_window_selection_and_kaiser_parameter() {
            // Independent wire/label fixture for a native catalog at the QML boundary.
            plot.windowCatalog={default_beta:8.6,maximum_beta:32,choices:[
                {value:"hann",label:"Hann"}, {value:"hamming",label:"Hamming"}, {value:"blackman",label:"Blackman"},
                {value:"rectangular",label:"Rectangular (None)"}, {value:"blackman_harris",label:"Blackman-Harris (4-term)"},
                {value:"flat_top",label:"Flat Top (5-term)"}, {value:"nuttall",label:"Nuttall (4-term)"}, {value:"kaiser",label:"Kaiser"}]}
            plot.adjustableRbw = true
            plot.restoreSettings({})
            verify(plot.detailsPopup.openChecked())
            tryCompare(plot.detailsPopup,"opened",true)
            const chooser=findChild(plot.detailsPopup.contentItem,"spectrumWindow")
            const beta=findChild(plot.detailsPopup.contentItem,"spectrumKaiserBeta")
            compare(chooser.count,8)
            compare(chooser.currentText,"Hann")
            verify(!beta.visible)
            const kaiser={window:"kaiser",rbw_hz:60000,window_parameters:{beta:12.5}}
            plot.restoreSettings(kaiser)
            compare(chooser.currentText,"Kaiser")
            verify(beta.visible)
            compare(Number(beta.text),12.5)
            compare(plot.settings(plot.requestedRbwHz,plot.requestedWindow),kaiser)
            plot.restoreSettings({window:"flat_top"})
            verify(!beta.visible)
            compare(plot.settings(plot.requestedRbwHz,plot.requestedWindow),{window:"flat_top",rbw_hz:30000})
            plot.restoreSettings({})
            plot.detailsPopup.close()
            plot.adjustableRbw=false
        }

        function centerAlpha() {
            const canvas = findChild(plot, "saCanvas");
            verify(canvas && canvas.available);
            canvas.requestPaint();
            waitForRendering(canvas);
            wait(paintSettleMs);
            const x = canvas.leftMargin + (canvas.width - canvas.leftMargin - canvas.rightMargin) * centerFraction;
            const y = canvas.topMargin + (canvas.height - canvas.topMargin - canvas.bottomMargin) * centerFraction;
            return canvas.getContext("2d").getImageData(Math.floor(x), Math.floor(y), 1, 1).data[3];
        }

        function test_original_null_hole_has_no_joined_line_or_finite_floor() {
            const left = {x: 0, y: 0.25, minimum_y: 0.25, readout: "Original left"};
            const right = {x: 1, y: 0.75, minimum_y: 0.75, readout: "Original right"};
            plot.viewport = viewport([left, right]);
            verify(centerAlpha() > 0, "Positive control must draw the original continuous line.");
            const absent = {x: 0.5, y: null, minimum_y: null, readout: "Missing original estimate"};
            plot.viewport = viewport([left, absent, right]);
            compare(centerAlpha(), 0, "A missing original value must break the curve.");
            plot.selectedIndex = 1;
            compare(plot.selectedPoint, absent);
            compare(centerAlpha(), 0, "Selecting a missing value must not invent a marker or floor.");
            compare(plot.viewport.points[1].y, null);
        }

        function test_exact_zero_coordinate_is_drawn_and_selection_preserves_original_details() {
            const zero = {x: 0.5, y: 0, minimum_y: 0, power_per_hz: 0, readout: "Actual zero"};
            plot.viewport = viewport([zero]);
            plot.selectedIndex = 0;
            compare(plot.selectedPoint, zero);
            compare(plot.selectedPoint.power_per_hz, 0);
            const canvas = findChild(plot, "saCanvas");
            compare(canvas.Accessible.name, "Original backend response (dB)");
            compare(canvas.Accessible.description, "Actual zero");
            waitForRendering(canvas);
        }

        function test_extended_axis_displays_complete_original_scientific_tick_labels() {
            const canvas = findChild(plot, "saCanvas");
            // Historical downstream axis geometry remains the default.
            compare(canvas.leftMargin, 60);
            plot.valueAxisWidth = plot.extendedValueAxisWidth;
            const value = viewport([]);
            const original = "9.9999e-308";
            value.y_ticks = [{y: 0.5, label: original}];
            plot.viewport = value;
            canvas.requestPaint();
            waitForRendering(canvas);
            wait(paintSettleMs);
            // Original text plus the existing nine-pixel label gap must fit.
            verify(canvas.getContext("2d").measureText(original).width + 9 < canvas.leftMargin);
            compare(plot.viewport.y_ticks[0].label, original);
            plot.valueAxisWidth = plot.compactValueAxisWidth;
        }
    }
}
