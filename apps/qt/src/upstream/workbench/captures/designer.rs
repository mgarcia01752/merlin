/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded synthetic previews/exports; generation stays behind the public facade.
use super::{
    constants::CAPTURE_SOURCE_SHARED_ROOTS, inspection, CaptureSource, Family, Model, Request,
    Retained, RetainedResources, RetentionBudget, SharedSource,
};
use merlin::upstream::inputs::{SyntheticRxmerCapture, MAX_SYNTHETIC_RXMER_REQUEST_BYTES};
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    mem::size_of,
    path::{Path, PathBuf},
    sync::Arc,
};

mod model_plot;
use model_plot::ModelPlot;

const BINARY_NAME: &str = "synthetic-cmts-rxmer.bin";
const SIDECAR_NAME: &str = "synthetic-cmts-rxmer.bin.merlin.json";

/// Actual separately owned source buffers; their lengths are admitted together.
pub(super) struct Source {
    request: Box<[u8]>,
    material: Material,
}

/// Selects original artifact bytes or model data for an RxMER design.
enum Material {
    Wire { artifact: Box<[u8]> },
    Model(ModelPlot),
}

#[cfg(test)]
mod tests;

/// Generates and admits one immutable independent preview on the capture worker.
/// # Arguments
/// * `request` - Original bounded design envelope, never a scientific result.
/// * `budget` - Shared application retained-data counter, also charging old views.
/// # Returns
/// An admitted source and bounded plotted public capture observations.
/// # Errors
/// Public generation, retained-owner or presentation overflow before adoption.
pub(super) fn generate(
    request: &[u8],
    budget: &RetentionBudget,
) -> Result<(SharedSource, Value), String> {
    let text = std::str::from_utf8(request).map_err(|error| error.to_string())?;
    let (original, material, extra_bytes) = if let Some(model) = ModelPlot::from_design(text)? {
        let bytes = model.bytes()?;
        (Box::default(), Material::Model(model), bytes)
    } else {
        let generated =
            SyntheticRxmerCapture::design_from_json(text).map_err(|error| error.to_string())?;
        let artifact = generated
            .to_json()
            .map_err(|error| error.to_string())?
            .into_bytes()
            .into_boxed_slice();
        let bytes = artifact.len();
        (
            Box::<[u8]>::from(generated.capture().original_bytes()),
            Material::Wire { artifact },
            bytes,
        )
    };
    let payload_bytes = size_of::<Retained<CaptureSource>>()
        .checked_add(original.len())
        .and_then(|bytes| bytes.checked_add(original.len()))
        .and_then(|bytes| bytes.checked_add(request.len()))
        .and_then(|bytes| bytes.checked_add(extra_bytes))
        .ok_or("Designer source size overflowed.")?;
    let reservation = budget
        .reserve_resources(RetainedResources {
            payload_bytes,
            shared_roots: CAPTURE_SOURCE_SHARED_ROOTS,
            ..Default::default()
        })
        .map_err(|error| format!("{error:?}"))?;
    let source = Arc::new(reservation.retain(CaptureSource {
        family: Family::Rxmer,
        delivery: original.clone(),
        original,
        design: Some(Source {
            request: request.into(),
            material,
        }),
    }));
    let view = view(&source, 0, 0)?;
    Ok((source, view))
}

/// Projects native model values or decoded CMTS wire values on their exact physical grid.
/// # Arguments
/// * `source` - Admitted design request with its immutable model series or wire evidence.
/// * `first`, `count` - Original viewport; zero count restores bounded full span.
/// # Returns
/// Source-labelled plot and exact request witness on the upstream grid.
/// # Errors
/// Missing generated source, decoder/viewport or UTF-8 transport failures.
pub(super) fn view(source: &SharedSource, first: usize, count: usize) -> Result<Value, String> {
    let data = source.value();
    let design = data
        .design
        .as_ref()
        .ok_or("Preview a synthetic design first.")?;
    let (mut view, plot_summary) = match &design.material {
        Material::Model(model) => (
            json!({
                "plot": model.viewport(first, count)?,
                "metadata_rows": [], "page": {}, "native_model_values": true,
                "summary": "Native synthetic RxMER. Preview and Apply retain model precision; PNM export uses quarter-dB encoding."
            }),
            "Native model RxMER with the original missing carriers.",
        ),
        Material::Wire { .. } => {
            let mut view = inspection::inspect_existing(
                Family::Rxmer,
                &data.delivery,
                &data.original,
                first,
                count,
            )?;
            let request: Value =
                serde_json::from_slice(&design.request).map_err(|error| error.to_string())?;
            let generated_baseline;
            let measured_baseline;
            let (baseline, plot_summary) = if request["source"]["kind"] == "measured" {
                let bytes = <Vec<u8> as serde::Deserialize>::deserialize(
                    &request["source"]["baseline_pnm"],
                )
                .map_err(|error| error.to_string())?;
                measured_baseline = merlin::upstream::inputs::RxmerCapture::from_pnm(&bytes)
                    .map_err(|error| error.to_string())?;
                (
                    &measured_baseline,
                    "Loaded CMTS RxMER with the original carrier grid and gaps.",
                )
            } else {
                generated_baseline =
                    SyntheticRxmerCapture::from_json(&request["request"].to_string())
                        .map_err(|error| error.to_string())?;
                (
                    generated_baseline.capture(),
                    "Synthetic CMTS probe target with the configured carrier gaps.",
                )
            };
            let generated = merlin::upstream::inputs::RxmerCapture::from_pnm(&data.original)
                .map_err(|error| error.to_string())?;
            view["plot"] = super::plot::with_comparison(&generated, Some(baseline), first, count)?;
            view["summary"] =
                "Preview shows the quarter-dB readings used for CMTS PNM export.".into();
            (view, plot_summary)
        }
    };
    view["title"] = "Upstream RxMER Designer".into();
    view["plot"]["axis_label"] = "Designed upstream RxMER (dB)".into();
    view["plot"]["summary"] = plot_summary.into();
    view["request"] = std::str::from_utf8(&design.request)
        .map_err(|error| error.to_string())?
        .into();
    view["synthetic"] = true.into();
    Ok(view)
}

/// Exports one admitted preview to an exclusive new directory using the public wire encoder.
/// # Arguments
/// * `source` - Frozen request and preview, independent of later edits.
/// * `directory` - User-selected new destination; no existing path is replaced.
/// # Returns
/// Unit only after both files have been flushed. A failed write can leave a new
/// incomplete directory; no success is reported and user inputs are unchanged.
/// # Errors
/// Unencodable wire values, absent provenance, existing output or filesystem/write failures.
pub(super) fn export(source: &SharedSource, directory: &Path) -> Result<(), String> {
    let data = source.value();
    let design = data
        .design
        .as_ref()
        .ok_or("Preview a synthetic design first.")?;
    // A native model has no wire file until export. Fail before creating a directory if it cannot be encoded.
    let generated;
    let sidecar;
    let (binary, artifact): (&[u8], &[u8]) = match &design.material {
        Material::Wire { artifact } => (&data.original, artifact),
        Material::Model(_) => {
            let request =
                std::str::from_utf8(&design.request).map_err(|error| error.to_string())?;
            generated = SyntheticRxmerCapture::design_from_json(request).map_err(|error| {
                format!("This native RxMER model cannot be exported as a CMTS PNM file: {error}")
            })?;
            sidecar = generated.to_json().map_err(|error| error.to_string())?;
            (generated.capture().original_bytes(), sidecar.as_bytes())
        }
    };
    fs::create_dir(directory).map_err(|error| format!("Choose a new output folder: {error}"))?;
    for (name, bytes) in [(BINARY_NAME, binary), (SIDECAR_NAME, artifact)] {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(name))
            .map_err(|error| error.to_string())?;
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

impl Model {
    /// Stages one bounded design independently of loaded captures and simulations.
    /// # Arguments
    /// * `request` - Original versioned request; all scientific checks remain native.
    /// # Returns
    /// Unit after worker admission; Poll alone publishes an accepted preview.
    /// # Errors
    /// Busy, request-byte, ownership or worker failures preserve the old preview.
    pub(crate) fn preview_rxmer_design(&mut self, request: &[u8]) -> Result<(), String> {
        self.ensure_configuration_idle()?;
        if request.len() > MAX_SYNTHETIC_RXMER_REQUEST_BYTES {
            return Err("RxMER design exceeds the request byte limit.".into());
        }
        self.check_rxmer_preview_source(request)?;
        let reservation = self
            .application
            .budget()
            .reserve_resources(RetainedResources {
                payload_bytes: size_of::<Retained<Box<[u8]>>>() + request.len(),
                ..Default::default()
            })
            .map_err(|error| format!("{error:?}"))?;
        self.queue_capture(Request::Design {
            request: reservation.retain(request.into()),
        })
    }

    /// Queues an original generated viewport without regenerating scientific data.
    /// # Arguments
    /// * `first`, `count` - Original physical reading offsets; zero count is Full Span.
    /// # Returns
    /// Unit after dispatch; previous values survive rejected viewports.
    /// # Errors
    /// Busy, absent preview or worker admission failure.
    pub(crate) fn plot_rxmer_design(&mut self, first: usize, count: usize) -> Result<(), String> {
        self.ensure_configuration_idle()?;
        let source = self.designer.as_ref().ok_or("Preview a design first.")?;
        self.queue_capture(Request::Plot {
            source: Arc::clone(&source.value().source),
            first,
            count,
        })
    }

    /// Saves the actual preview pair without reinterpreting its request or values.
    /// # Arguments
    /// * `directory` - New local directory chosen through the native adapter.
    /// # Returns
    /// Unit after worker dispatch; only Poll establishes successful writing.
    /// # Errors
    /// Busy, missing preview, path ownership or thread admission failure.
    pub(crate) fn save_rxmer_design(&mut self, directory: PathBuf) -> Result<(), String> {
        self.ensure_configuration_idle()?;
        let source = self
            .designer
            .as_ref()
            .ok_or("Preview a design before saving.")?;
        let reservation = self
            .application
            .budget()
            .reserve_resources(RetainedResources {
                payload_bytes: size_of::<Retained<PathBuf>>() + directory.capacity(),
                ..Default::default()
            })
            .map_err(|error| format!("{error:?}"))?;
        self.queue_capture(Request::ExportDesign {
            source: Arc::clone(&source.value().source),
            directory: reservation.retain(directory),
        })
    }

    /// Cancels only pending Designer publication, preserving both scientific engines.
    /// # Returns
    /// Unit; finite in-flight work terminates through the existing bounded queue.
    /// Files already written by an accepted Save are never deleted on close.
    pub(crate) fn cancel_rxmer_design(&mut self) {
        if matches!(
            self.pending,
            Some(super::super::Pending::Capture { designer: true, .. })
        ) {
            self.preparation_cancelled = true;
        }
    }

    /// Borrows the independently admitted Designer presentation for shell polling.
    /// # Returns
    /// A bounded copy or null; loaded captures and accepted configuration are separate.
    pub(in crate::upstream::workbench) fn designer_state(&self) -> Value {
        self.designer.as_ref().map_or(Value::Null, |display| {
            let mut view = display.value().view.clone();
            view["error"] = self.error.message().into();
            json!({"family":"rxmer","view":view})
        })
    }
}
