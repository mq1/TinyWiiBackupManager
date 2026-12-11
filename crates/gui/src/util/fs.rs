// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use itertools::Itertools;
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};
use walkdir::{DirEntry, WalkDir};

fn skip_hidden(entry: &DirEntry) -> bool {
    entry
        .file_name()
        .as_encoded_bytes()
        .first()
        .is_some_and(|&b| b != b'.')
}

fn should_keep(entry: &DirEntry, exts: &[&str]) -> bool {
    if entry.file_type().is_file() {
        let Some(filename) = entry.file_name().to_str() else {
            return false;
        };

        if filename.ends_with(".part1.iso") {
            return false;
        }

        let Some(file_ext) = entry.path().extension().and_then(OsStr::to_str) else {
            return false;
        };

        if !exts.contains(&file_ext) {
            return false;
        }
    }

    true
}

pub fn recursive_file_scan(path: &Path, exts: &[&str]) -> Vec<PathBuf> {
    WalkDir::new(path)
        .into_iter()
        .filter_entry(skip_hidden)
        .filter_entry(|e| should_keep(e, exts))
        .filter_map(Result::ok)
        .collect_vec()
        .into_iter()
        .filter(|e| e.file_type().is_file()) // keep only files
        .map(DirEntry::into_path)
        .collect()
}
