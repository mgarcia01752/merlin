/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "fixtures"
import "../qml/shared/theme"
import "../qml/downstream/measurements"

Pane {
    id: host
    width:1200; height:800; visible:true
    PresentationBudget { id:budget; maximumBytes:1000000; maximumEntries:50000; maximumViews:24; maximumOpen:8 }
    Theme { id:paletteOwner; presentationBackendFactory:budget.createAdapter }
    QtObject {
        id: backend
        property var saved: ({receiver_mode:"supplied_channel"})
        function current() { return "{}" }
        function channel_design(text) {
            const q=JSON.parse(text)
            const echoes=[{enabled:true,delay_us:0.5,level_dbc:-20,phase_degrees:0}]
            if (q.action==="initialize") return JSON.stringify({recipe:{preset:"no_echo",baseline:{kind:"unity"},echoes:[],tunnel:null},
                has_capture:false,tunnel:null,presets:[{id:"no_echo",name:"Unity",echoes:[]},{id:"short",name:"Short",echoes:echoes}]})
            if(q.recipe.echoes.length>1) return JSON.stringify({error:"Duplicate echo delay"})
            const view={points:[],x_ticks:[],y_ticks:[]}
            return JSON.stringify({frequency:view,impulse:view,diagnostics:{taps:q.recipe.echoes.length+1,rms_complex_error:0,maximum_complex_error:0,causal_shift_samples:0,discarded_energy_fraction:0},omitted_voltage:0})
        }
        function apply(text,settings) { saved=JSON.parse(text); return "" }
    }
    ChannelEstimationDesigner {
        id: editor; theme:paletteOwner; backend:backend; settingsBackend:backend
        runState:({busy:false,options:backend.saved})
    }
    TestCase {
        name:"DownstreamChannelDesigner"; when:windowShown
        function test_transaction() {
            verify(editor.openChecked()); tryVerify(()=>editor.ready)
            editor.selectPreset(1); tryVerify(()=>editor.ready)
            compare(editor.report.diagnostics.taps,2)
            editor.reject(); tryVerify(()=>!editor.visible)
            verify(!backend.saved.channel_filter)
            verify(editor.openChecked()); tryVerify(()=>editor.ready)
            compare(editor.recipe.preset,"no_echo")
            editor.selectPreset(1); tryVerify(()=>editor.ready)
            editor.applyDesign(); tryVerify(()=>!editor.visible)
            compare(backend.saved.channel_filter.recipe.preset,"short")
            compare(backend.saved.receiver_mode,"supplied_channel")
            verify(editor.openChecked()); tryVerify(()=>editor.ready)
            editor.update({echoes:editor.recipe.echoes.concat(editor.recipe.echoes)})
            tryVerify(()=>editor.warning.visible); verify(!editor.ready)
            compare(backend.saved.channel_filter.recipe.echoes.length,1)
            editor.warning.close(); editor.reject()
        }
    }
}
