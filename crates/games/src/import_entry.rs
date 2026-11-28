// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use anyhow::{Context, Result};
use itertools::Itertools;
use std::{
    cmp::Ordering,
    ffi::OsStr,
    fs::File,
    path::{Path, PathBuf},
};
use wii_disc_info::game_id::GameID;
use zip::ZipArchive;

#[derive(Debug, Clone)]
pub struct ImportEntry {
    pub path: PathBuf,
    pub meta: wii_disc_info::Meta,
    id: [u8; 5],
}

impl ImportEntry {
    pub fn new(path: PathBuf) -> Result<Self> {
        let filename = path
            .file_name()
            .and_then(OsStr::to_str)
            .context("Invalid filename")?;

        let meta = if filename.ends_with(".zip") || filename.ends_with(".ZIP") {
            let f = File::open(&path)?;
            let mut archive = ZipArchive::new(f)?;
            let mut first_entry = archive.by_index(0)?;
            wii_disc_info::Meta::read(&mut first_entry)?
        } else {
            let mut f = File::open(&path)?;
            wii_disc_info::Meta::read(&mut f)?
        };

        let id = {
            let game_id = meta.game_id().to_u32().to_ne_bytes();
            let is_disc1 = filename.contains("(Disc 1)");
            let is_disc2 = filename.contains("(Disc 2)");

            let mut buf = [0; 5];

            buf[0..4].copy_from_slice(&game_id);
            buf[4] = is_disc1 as u8 | ((is_disc2 as u8) << 1);

            buf
        };

        Ok(Self { path, meta, id })
    }

    #[must_use]
    #[inline]
    fn is_multidisc(&self) -> bool {
        self.id[5] != 0
    }

    #[must_use]
    #[inline]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    #[inline]
    pub fn meta(&self) -> &wii_disc_info::Meta {
        &self.meta
    }
}

impl PartialEq for ImportEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id.eq(&other.id)
    }
}
impl Eq for ImportEntry {}

impl PartialOrd for ImportEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ImportEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

pub fn keep_valid_games(
    games: impl IntoIterator<Item = PathBuf>,
    existing_ids: &[GameID],
) -> Vec<ImportEntry> {
    let mut entries = games
        .into_iter()
        .map(ImportEntry::new)
        .filter_map(Result::ok)
        .collect_vec();

    // remove duplicates
    entries.sort_unstable();
    entries.dedup();

    // filter out existing games; if it's a dual disc, try anyways
    entries.retain(|entry| entry.is_multidisc() || !existing_ids.contains(&entry.meta.game_id()));

    entries
}
