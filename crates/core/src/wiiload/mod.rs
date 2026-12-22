// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::util::http::{get_bytes, timeout::GENERIC_DOWNLOAD};
use anyhow::{Context, Result};
use std::{
    ffi::OsStr,
    fs::File,
    io::{BufReader, Cursor},
    path::Path,
};

mod util;

pub fn download_and_send(uri: &str, wii_ip: &str) -> Result<String> {
    let filename = uri.split('/').next_back().context("invalid filename")?;

    let bytes = get_bytes(uri, GENERIC_DOWNLOAD)?;
    let conn = util::connect(wii_ip)?;

    let msg = if let Some(filename) = filename.strip_suffix(".zip") {
        let reader = Cursor::new(bytes);
        let (data, excluded_files) = util::rebuild_zip(reader)?;
        wiiload::send_slice(conn, filename, data)?;

        format!(
            "Sent {filename} to {wii_ip} ({} excluded files)",
            excluded_files.len()
        )
    } else {
        wiiload::compress_then_send_slice(conn, filename, bytes)?;

        format!("Sent {filename} to {wii_ip}")
    };

    Ok(msg)
}

pub fn send_file(path: &Path, wii_ip: &str) -> Result<String> {
    let filename: Box<str> = path
        .file_name()
        .and_then(OsStr::to_str)
        .context("invalid filename")?
        .into();

    let file = File::open(path)?;
    let conn = util::connect(wii_ip)?;

    let msg = if let Some(filename) = filename.strip_suffix(".zip") {
        let (data, excluded_files) = util::rebuild_zip(file)?;
        wiiload::send_slice(conn, filename, data)?;

        format!(
            "Sent {filename} to {wii_ip} ({} excluded files)",
            excluded_files.len()
        )
    } else {
        let reader = BufReader::new(file);
        wiiload::compress_then_send(conn, &filename, reader)?;

        format!("Sent {filename} to {wii_ip}")
    };

    Ok(msg)
}
