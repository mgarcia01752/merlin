// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Private observer copied into temporary exports only. One process per point.
use std::{cell::RefCell, collections::HashMap, fs::File, io::Write, path::PathBuf};

thread_local! {
    static FILES: RefCell<HashMap<&'static str, File>> = RefCell::new(HashMap::new());
}

/// Preserve the exact ordered byte stream. No conversion through text.
pub fn bytes(stage: &'static str, data: &[u8]) {
    FILES.with_borrow_mut(|files| {
        let stream = files.entry(stage).or_insert_with(|| {
            let root = PathBuf::from(std::env::var_os("MERLIN_TRACE").unwrap());
            File::options()
                .create(true)
                .append(true)
                .open(root.join(stage))
                .unwrap()
        });
        stream.write_all(data).unwrap();
    });
}

/// Record scalar or interleaved complex components as binary64.
pub fn numbers(stage: &'static str, data: &[f64]) {
    let buffer: Vec<_> = data.iter().flat_map(|x| x.to_le_bytes()).collect();
    bytes(stage, &buffer);
}
