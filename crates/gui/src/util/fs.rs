// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use std::{ffi::OsStr, path::PathBuf};

fn should_keep_name(name: &[u8], exts: &[&str]) -> bool {
    let mut it = name.rsplit(|&b| b == b'.');
    let Some(file_ext) = it.next() else {
        return false;
    };

    if !exts.iter().any(|e| e.as_bytes() == file_ext) {
        return false;
    }

    if file_ext == b"iso" && it.next() == Some(b"part1") {
        return false;
    }

    true
}

pub fn recursive_file_scan(path: PathBuf, exts: &[&str]) -> Vec<PathBuf> {
    let mut res = Vec::new();
    let mut buf = vec![path];

    while let Some(dir) = buf.pop() {
        let Ok(entries) = dir.read_dir() else {
            continue;
        };

        for entry in entries.filter_map(Result::ok) {
            let Ok(filetype) = entry.file_type() else {
                continue;
            };
            let is_dir = filetype.is_dir();
            if !is_dir && !filetype.is_file() {
                continue;
            }

            let path = entry.path();
            let Some(name) = path.file_name().map(OsStr::as_encoded_bytes) else {
                continue;
            };

            // skip empty filenames and hidden stuff
            if name.first().is_none_or(|&b| b == b'.') {
                continue;
            }

            if is_dir {
                buf.push(path);
            } else if should_keep_name(name, exts) {
                res.push(path);
            }
        }
    }

    res
}
