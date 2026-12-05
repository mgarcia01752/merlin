/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Native pair destination and file transactions. Scientific admission belongs to the public API.
use super::*;
use crate::{
    downstream::workbench::project_load::{
        combined::{document, guards, unchanged, Attachment},
        SaveOptions,
    },
    shared::project_file::{stage_bytes, StagedFile},
    shell::{Direction, RetainedResources},
    upstream::workbench::Model,
};
use merlin::common::{CombinedProject, Project as PublicProject, MAX_PROJECT_COLLECTION_BYTES};
use std::sync::Arc;

/// Holds a staged combined file and its retained attachment until write completion.
pub(super) struct Write {
    staged: StagedFile,
    attachment: Attachment,
    export: bool,
    _guard: Retained<()>,
}

impl WorkbenchFileRust {
    pub(super) fn pair_state(&self) -> serde_json::Value {
        let current = guards(&self.context.application);
        let dirty = self.combined.as_ref().is_some_and(|a| {
            a.recovery_dirty
                || !unchanged(a.baseline.0, current.0)
                || !unchanged(a.baseline.1, current.1)
        });
        json!({"attached":self.combined.is_some(),"dirty":dirty,"pending":self.loader.combined.is_some(),
            "downstream_dirty":current.0.dirty,"upstream_dirty":current.1.dirty})
    }
    pub(super) fn resolve_pair(
        &mut self,
        upstream: &mut Model,
        discard: bool,
        cancel: bool,
    ) -> Result<serde_json::Value, String> {
        let pair = self
            .loader
            .combined
            .take()
            .ok_or("No combined Workbench is waiting to open.")?;
        if cancel {
            return Ok(json!({"cancelled":true}));
        }
        let (attachment, mut metadata) = pair.adopt(&self.context, upstream, discard)?;
        self.path = None;
        self.combined = Some(attachment);
        metadata["combined_opened"] = json!(true);
        Ok(metadata)
    }

    pub(super) fn save_pair(
        &mut self,
        upstream: &Model,
        mode: &str,
        options: Vec<u8>,
        path: PathBuf,
    ) -> Result<serde_json::Value, String> {
        if self.recovery.is_some()
            || self.loader.worker_running()
            || self.context.application.active().is_some()
        {
            return Err("Finish the active run or file operation before saving.".into());
        }
        let export = match mode {
            "combined" => None,
            "downstream" => Some(Direction::Downstream),
            "upstream" => Some(Direction::Upstream),
            _ => return Err("Unknown combined Save operation.".into()),
        };
        let app = self.context.application.clone();
        let path = project_path::admit(normalize_destination(path)?, app.budget())?;
        let identity = recovery::destination_identity(path.value())?;
        if export.is_some() {
            if self
                .combined
                .as_ref()
                .and_then(|a| a.path.as_ref())
                .is_some_and(|p| {
                    recovery::destination_identity(p.value()).ok().as_ref() == Some(&identity)
                })
            {
                return Err("Choose a different file for the individual project export.".into());
            }
        } else {
            for existing in [
                self.path.as_ref().map(|p| p.value().as_path()),
                upstream.project_path(),
            ]
            .into_iter()
            .flatten()
            {
                if recovery::destination_identity(existing)? == identity {
                    return Err(
                        "Choose a combined destination separate from the individual project files."
                            .into(),
                    );
                }
            }
        }
        if crate::platform::input_file::is_original(&app, path.value()) {
            return Err("A Workbench cannot replace an original input.".into());
        }
        let options = recovery::admit_options(options, app.budget())?;
        let sections = workbench_session::saved_sections(&self.context);
        let source = upstream
            .source_for_save(&app)?
            .ok_or("Configure the upstream Workbench before saving a combined project.")?;
        let expected = guards(&app);
        let ds = self
            .combined
            .as_ref()
            .filter(|a| unchanged(a.baseline.0, expected.0))
            .map(|a| Arc::clone(&a.documents.0));
        let us = self
            .combined
            .as_ref()
            .filter(|a| unchanged(a.baseline.1, expected.1))
            .map(|a| Arc::clone(&a.documents.1));
        let worker = app.clone();
        self.recovery = Some(recovery::launch(&app, move || {
            let b = worker.budget();
            let ds = match ds {
                Some(doc) => doc,
                None => {
                    let options: SaveOptions =
                        serde_json::from_slice(options.value()).map_err(|e| e.to_string())?;
                    document(options.encode(sections)?, b)?
                }
            };
            let us = match us {
                Some(doc) => doc,
                None => document(source.document()?, b)?,
            };
            let staged = match export {
                Some(Direction::Downstream) => stage_bytes(
                    path.value(),
                    ds.value(),
                    crate::shared::project_file::MAX_PROJECT_BYTES,
                )?,
                Some(Direction::Upstream) => stage_bytes(
                    path.value(),
                    us.value(),
                    crate::shared::project_file::MAX_PROJECT_BYTES,
                )?,
                None => {
                    let ds_project =
                        PublicProject::from_bytes(ds.value()).map_err(|e| e.to_string())?;
                    let us_project =
                        PublicProject::from_bytes(us.value()).map_err(|e| e.to_string())?;
                    let pair = CombinedProject::new(Arc::new(ds_project), Arc::new(us_project))
                        .map_err(|e| e.to_string())?;
                    stage_bytes(
                        path.value(),
                        pair.to_json().map_err(|e| e.to_string())?.as_bytes(),
                        MAX_PROJECT_COLLECTION_BYTES,
                    )?
                }
            };
            let fixed = b
                .reserve_resources(RetainedResources {
                    payload_bytes: std::mem::size_of::<Write>() + staged.path_bytes(),
                    ..Default::default()
                })
                .map_err(|e| format!("{e:?}"))?
                .retain(());
            Ok(recovery::Product::Combined(Box::new(Write {
                staged,
                attachment: Attachment {
                    recovery_dirty: false,
                    path: Some(path),
                    documents: (ds, us),
                    baseline: expected,
                },
                export: export.is_some(),
                _guard: fixed,
            })))
        })?);
        Ok(json!({"preparing":true}))
    }
    pub(super) fn publish_combined(
        &mut self,
        upstream: &mut Model,
        write: Write,
    ) -> Result<serde_json::Value, String> {
        let Write {
            staged,
            attachment,
            export,
            _guard,
        } = write;
        let Some(path) = attachment.path.as_ref() else {
            return Err("Missing combined Save destination.".into());
        };
        let app = &self.context.application;
        if crate::platform::input_file::is_original(app, path.value()) {
            return Err("A Workbench cannot replace an original input.".into());
        }
        app.publish_pair(attachment.baseline, !export, || {
            staged.publish(path.value())
        })?;
        if !export {
            let saved = attachment.baseline;
            let now = guards(app);
            self.refresh_save_guard(saved.0);
            upstream.refresh_save_guard(saved.1);
            for guard in [
                self.close_pair_guard.as_mut(),
                self.loader.combined.as_mut().map(|pair| &mut pair.expected),
            ]
            .into_iter()
            .flatten()
            {
                if *guard == saved {
                    *guard = now;
                }
            }
        }
        if !export {
            self.combined = Some(attachment);
        }
        Ok(json!({"combined_saved":!export,"exported":export,"preparing":false}))
    }
}

impl bridge::WorkbenchFile {
    /// Close both project sessions using the revisions originally shown in the prompt.
    pub fn combined_close(mut self: core::pin::Pin<&mut Self>, action: &QString) -> QString {
        use crate::shell::ReplacePermission;
        let mut owner = self.as_mut().rust_mut();
        let result = (|| match action.to_string().as_str() {
            "begin" => {
                owner.close_pair_guard = Some(guards(&owner.context.application));
                Ok(owner.pair_state())
            }
            "cancel" => {
                owner.close_pair_guard = None;
                Ok(json!({"cancelled":true}))
            }
            "discard" | "clean" => {
                let expected = owner
                    .close_pair_guard
                    .take()
                    .ok_or("No combined close decision is pending.")?;
                let permission = if action.to_string() == "discard" {
                    ReplacePermission::DiscardConfirmed
                } else {
                    ReplacePermission::RequireClean
                };
                owner
                    .context
                    .application
                    .close_projects(expected.0, expected.1, permission, permission)
                    .map_err(|e| format!("{e:?}"))?;
                Ok(json!({"closed":true}))
            }
            _ => Err("Unknown close action.".into()),
        })();
        recovery::response(result)
    }
    /// Return the two tabs to independent Save behavior after a successful File New.
    pub fn detach_combined(mut self: core::pin::Pin<&mut Self>) {
        self.as_mut().rust_mut().combined = None;
    }
    /// Inspect scalar attachment, dirty and pending decision flags.
    pub fn combined_state(&self) -> QString {
        QString::from(self.rust().pair_state().to_string())
    }
    /// Resolve the paired dirty decision on the Qt thread.
    /// # Safety
    /// The registered target must be live and exclusively borrowed on this GUI thread.
    pub unsafe fn resolve_combined(
        mut self: core::pin::Pin<&mut Self>,
        target: *mut bridge::UpstreamSession,
        discard: bool,
        cancel: bool,
    ) -> QString {
        // SAFETY: the native pointer is borrowed only for the synchronous adoption.
        recovery::response(unsafe {
            recovery::with_target(&mut self.as_mut().rust_mut(), target, |file, up| {
                file.resolve_pair(up, discard, cancel)
            })
        })
    }
    /// Select an explicit destination and start bounded publication off the GUI thread.
    /// # Safety
    /// The registered target must be live and exclusively borrowed on this GUI thread.
    pub unsafe fn save_combined(
        mut self: core::pin::Pin<&mut Self>,
        target: *mut bridge::UpstreamSession,
        mode: &QString,
        save_as: bool,
        options: &QString,
    ) -> QString {
        if options.len() > MAX_SAVE_OPTIONS_PACKET_BYTES as isize
            || mode.len() > "downstream".len() as isize
        {
            return recovery::response(
                Err("Combined Save request exceeds its input limit.".into()),
            );
        }
        let mode = mode.to_string();
        let result = (|| {
            let current = self.rust().combined.as_ref().and_then(|a| a.path.as_ref());
            let destination = if !save_as && mode == "combined" && current.is_some() {
                current.map(|p| p.value().clone())
            } else {
                let title = if mode == "combined" {
                    "Save Combined MERLIN Workbench"
                } else {
                    "Export Direction Workbench"
                };
                crate::platform::native_file_picker::save(title)?
                    .map(|uri| path(&uri))
                    .transpose()?
            };
            let Some(destination) = destination else {
                return Ok(json!({"cancelled":true}));
            };
            // SAFETY: neither QObject nor its borrow crosses into the file worker.
            unsafe {
                recovery::with_target(&mut self.as_mut().rust_mut(), target, |file, up| {
                    file.save_pair(up, &mode, options.to_string().into_bytes(), destination)
                })
            }
        })();
        recovery::response(result)
    }
}
