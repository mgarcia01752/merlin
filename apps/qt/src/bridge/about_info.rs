/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bundled application identity and license documents; no network or file reads.
use cxx_qt_lib::QString;
use serde_json::json;
#[cxx_qt::bridge]
pub mod bridge {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Carries Qt UTF-16 text across the native bridge.
        type QString = cxx_qt_lib::QString;
    }
    extern "RustQt" {
        /// Exposes application version and build information to the About dialog.
        #[qobject]
        #[qml_element]
        type AboutInfo = super::AboutInfoRust;
        /// Reports the version compiled from this package's reviewed Cargo metadata.
        /// # Returns
        /// The application version; no independently maintained UI constant.
        #[qinvokable]
        fn version(self: &AboutInfo) -> QString;
        /// Returns one whitelisted bundled license or attribution document.
        /// # Arguments
        /// * `key` - gpl, apache, notice, or pnm identifiers.
        /// # Returns
        /// Bounded title/text JSON; unknown keys return an explicit diagnostic.
        #[qinvokable]
        fn license_document(self: &AboutInfo, key: &QString) -> QString;
        /// Returns a whitelisted offline FAQ topic or the complete index.
        /// # Arguments
        /// * `code` - Known diagnostic code; empty selects the index.
        /// # Returns
        /// Bounded title/Markdown JSON, with an error for unknown topic keys.
        #[qinvokable]
        fn faq_document(self: &AboutInfo, code: &QString) -> QString;
    }
}
/// Stateless About-dialog adapter, independent of scientific state.
#[derive(Default)]
pub struct AboutInfoRust;
impl bridge::AboutInfo {
    /// Adapts a bundled FAQ topic without filesystem or network access.
    /// # Arguments
    /// * `code` - Empty for the index or a recognized diagnostic code.
    /// # Returns
    /// Bounded title/Markdown JSON; unknown keys never become file paths.
    pub fn faq_document(&self, code: &QString) -> QString {
        QString::from(crate::downstream::help::faq_document(&code.to_string()).to_string())
    }
    /// Reports the build's package version without I/O.
    /// # Returns
    /// Same version as the compiled Qt package.
    pub fn version(&self) -> QString {
        QString::from(env!("CARGO_PKG_VERSION"))
    }
    /// Adapts a fixed bundled document for offline display.
    /// # Arguments
    /// * `key` - Whitelisted document selector, never a filesystem path.
    /// # Returns
    /// Document title/body, or an unavailable-document message.
    pub fn license_document(&self, key: &QString) -> QString {
        let (title, text) = match key.to_string().as_str() {
            "gpl" => (
                "GNU General Public License v3",
                include_str!("../../LICENSE"),
            ),
            "apache" => ("Apache License 2.0", include_str!("../../../../LICENSE")),
            "notice" => ("MERLIN Notices", include_str!("../../NOTICE")),
            "pnm" => (
                "PNM Decoder Notices",
                include_str!("../../third-party/pnm-NOTICE"),
            ),
            _ => ("Document Unavailable", "Unknown bundled license document."),
        };
        QString::from(json!({"title":title,"text":text}).to_string())
    }
}
