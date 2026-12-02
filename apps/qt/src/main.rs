/*
 * Copyright 2026 PNM Viewer contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod bridge;
mod downstream;
mod platform;
mod shared;
// Application ownership contracts are shared by the direction adapters;
// scientific implementations remain exclusively behind the merlin facade.
pub mod shell;
pub mod upstream;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
pub(crate) use downstream::instruments::{
    spectrum as spectrum_view, transmitter as transmitter_instruments,
};

/// Starts the native workbench and its Rust simulation adapters.
///
/// # Panics
/// Terminates if Qt cannot construct its application or engine.
fn main() {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    let image_review = arguments.iter().position(|argument| {
        matches!(
            argument.as_str(),
            "--prbs-review" | "--execution-review" | "--iuc-performance-review"
        )
    });
    if let Some(index) = image_review {
        let Some(destination) = arguments.get(index + 2) else {
            eprintln!("Provide a review scenario and a new PNG filename.");
            std::process::exit(1);
        };
        // Reserve the new output before Qt opens any input or renders a frame.
        // Concurrent captures and paths to existing projects must fail closed.
        if let Err(error) = std::fs::File::create_new(destination) {
            eprintln!("Cannot create review image {destination}: {error}");
            std::process::exit(1);
        }
    }
    if arguments
        .first()
        .is_some_and(|argument| argument == "--install-update")
    {
        let result = arguments
            .get(1)
            .ok_or("Provide the update directory.".to_string())
            .and_then(|path| platform::updates::install::elevated(std::path::Path::new(path)));
        if let Err(message) = result {
            eprintln!("{message}");
            std::process::exit(1);
        }
        return;
    }
    if arguments
        .first()
        .is_some_and(|argument| argument == "--version")
    {
        println!("MERLIN {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if arguments
        .first()
        .is_some_and(|argument| argument == "--check-workbench")
    {
        let check = || -> Result<(), String> {
            let path = arguments.get(1).ok_or("Provide a workbench JSON path.")?;
            downstream::workbench::project_file::check_file(std::path::Path::new(path))
        };
        if let Err(message) = check() {
            eprintln!("{message}");
            std::process::exit(1);
        }
        println!("Workbench inputs accepted.");
        return;
    }
    // GTK's native chooser runs before Qt starts, in a separate presentation-only
    // process, so the two toolkits cannot consume each other's pending UI events.
    if matches!(
        std::env::args().nth(1).as_deref(),
        Some(
            "--native-file-picker"
                | "--native-file-picker-multiple"
                | "--native-save-picker"
                | "--native-workbench-picker"
                | "--native-rxmer-save-picker"
                | "--native-rxmer-json-picker"
                | "--native-rxmer-folder-picker"
        )
    ) {
        platform::native_file_picker::run_helper(
            &std::env::args().nth(2).unwrap_or_default(),
            std::env::args().nth(1).as_deref() == Some("--native-file-picker-multiple"),
            std::env::args().nth(1).as_deref() == Some("--native-save-picker"),
            std::env::args().nth(1).as_deref() == Some("--native-workbench-picker"),
            matches!(
                std::env::args().nth(1).as_deref(),
                Some(
                    "--native-rxmer-save-picker"
                        | "--native-rxmer-folder-picker"
                        | "--native-rxmer-json-picker"
                )
            ),
            std::env::args().nth(1).as_deref() == Some("--native-rxmer-folder-picker"),
            std::env::args().nth(1).as_deref() == Some("--native-rxmer-json-picker"),
        );
        return;
    }
    if arguments
        .iter()
        .any(|argument| argument == "--help" || argument == "-h")
    {
        println!("Usage: merlin-qt [--workbench FILE|-] [--debug-ui]\n\n  --workbench FILE  Open a workbench without a file chooser\n  --workbench -     Read workbench JSON from standard input\n  --debug-ui        Show loading elapsed time\n  --check-workbench FILE  Validate a workbench without opening the UI\n  --version        Print the application version\n\nExample: merlin-qt --workbench - < workbench.merlin.json");
        return;
    }
    let startup_context = downstream::workbench::session::Context::default();
    if let Err(message) = platform::startup::parse(&arguments).and_then(|options| {
        platform::startup::configure(options, startup_context.application.budget())
    }) {
        eprintln!("{message}");
        std::process::exit(1);
    }
    if let Err(error) = platform::logging::initialize(platform::startup::debug_ui()) {
        eprintln!("Cannot initialize logging: {error}");
        std::process::exit(1);
    }
    let control_style = platform::application_style::configure();
    if control_style != "Fusion" {
        eprintln!("Cannot configure palette-aware Qt controls: {control_style}");
        std::process::exit(1);
    }
    if arguments.iter().any(|argument| argument == "--smoke-test") {
        println!("MERLIN_QT_STYLE={control_style}");
    }
    let mut application = QGuiApplication::new();
    application
        .as_mut()
        .expect("Qt application unavailable")
        .set_application_name(&QString::from("merlin"));
    QGuiApplication::set_desktop_file_name(&QString::from("merlin"));
    let entry = QUrl::from("qrc:/qt/qml/Merlin/Workbench/qml/Main.qml");
    // Review source QML against the real native adapter between expensive embedded builds.
    // Only a debug binary can select its own checkout, and only during a visual checkpoint.
    #[cfg(debug_assertions)]
    let entry = if arguments.iter().any(|a| {
        matches!(
            a.as_str(),
            "--ofcfg-review" | "--prbs-review" | "--execution-review" | "--iuc-performance-review"
        )
    }) && arguments.iter().any(|a| a == "--review-source-qml")
    {
        QUrl::from_local_file(&QString::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/qml/Main.qml"
        )))
    } else {
        entry
    };
    let mut engine = QQmlApplicationEngine::new();
    engine
        .as_mut()
        .expect("Qt QML engine unavailable")
        .load(&entry);
    let status = application
        .as_mut()
        .expect("Qt application unavailable")
        .exec();
    if status != 0 && image_review.is_some() {
        drop(engine);
        drop(application);
        std::process::exit(status);
    }
}
