// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::util::http::timeout::CONNECT_TO_WII;
use anyhow::{Context, Result};
use std::{
    borrow::Cow,
    io::{Cursor, Read, Seek},
    net::{IpAddr, SocketAddr, TcpStream},
    time::Duration,
};
use wiiload::WIILOAD_PORT;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

pub fn connect(wii_ip: &str) -> Result<TcpStream> {
    let wii_ip = wii_ip.parse::<IpAddr>()?;
    let addr = SocketAddr::new(wii_ip, WIILOAD_PORT);
    let timeout = Duration::from_secs(CONNECT_TO_WII);

    let stream = TcpStream::connect_timeout(&addr, timeout)?;
    Ok(stream)
}

fn is_app_main_file(filename: &str) -> bool {
    filename.ends_with("boot.dol") || filename.ends_with("boot.elf")
}

fn find_app_main_file(
    archive: &mut ZipArchive<impl std::io::Read + std::io::Seek>,
) -> Option<String> {
    archive
        .file_names()
        .filter_map(Result::ok)
        .find(|filename| is_app_main_file(filename))
        .map(Cow::into_owned)
}

pub fn rebuild_zip<R: Read + Seek>(reader: R) -> Result<(Vec<u8>, Vec<String>)> {
    let mut archive = ZipArchive::new(reader)?;

    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9));

    let app_main_file = find_app_main_file(&mut archive).context("Failed to find app main file")?;
    let (app_dir, _) = app_main_file
        .rsplit_once('/')
        .context("Failed to get app dir")?;

    let (_, app_name) = app_dir.rsplit_once('/').context("Failed to get app name")?;

    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mut excluded_files = Vec::with_capacity(archive.len());

    for i in 0..archive.len() {
        let mut f = archive.by_index(i)?;
        let filename = f.name()?;

        if let Some(stripped_filename) = filename.strip_prefix(app_dir) {
            let new_filename = format!("{app_name}{stripped_filename}");

            if f.is_file() {
                writer.start_file(new_filename, options)?;
                std::io::copy(&mut f, &mut writer)?;
            } else if f.is_dir() {
                writer.add_directory(new_filename, options)?;
            }
        } else {
            excluded_files.push(filename.into_owned());
        }
    }

    let data = writer.finish()?.into_inner();

    Ok((data, excluded_files))
}
