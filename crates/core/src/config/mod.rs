// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::config::contents::{
    ConfigContents, PreferredLanguage, SortBy, ThemePreference, TxtCodesSource, ViewAs,
};
use anyhow::Result;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub mod contents;

#[derive(Debug, Clone)]
pub struct Config {
    path: PathBuf,
    contents: ConfigContents,
}

impl Config {
    pub fn load(data_dir: &'static Path) -> Self {
        let path = data_dir.join("config.json");

        let res = (|| {
            let s = fs::read_to_string(&path)?;
            let mut contents = serde_json::from_str::<ConfigContents>(&s)?;

            // invalidate mount point if it doesn't exist anymore
            if let Some(mount_point) = &contents.mount_point
                && (mount_point.as_os_str().is_empty() || fs::read_dir(mount_point).is_err())
            {
                contents.mount_point = None;
            }

            Ok::<_, anyhow::Error>(contents)
        })();

        let contents = res.unwrap_or_default();

        Self { path, contents }
    }

    pub fn write(&self) -> Result<()> {
        let s = serde_json::to_string_pretty(&self.contents)?;
        fs::write(&self.path, s)?;

        Ok(())
    }
}

// GETTERS
impl Config {
    pub fn always_split(&self) -> bool {
        self.contents.always_split
    }

    pub fn mount_point(&self) -> Option<&Path> {
        self.contents.mount_point.as_deref()
    }

    pub fn remove_sources_apps(&self) -> bool {
        self.contents.remove_sources_apps
    }

    pub fn remove_sources_games(&self) -> bool {
        self.contents.remove_sources_games
    }

    pub fn scrub_update_partition(&self) -> bool {
        self.contents.scrub_update_partition
    }

    pub fn sort_by(&self) -> SortBy {
        self.contents.sort_by
    }

    pub fn view_as(&self) -> ViewAs {
        self.contents.view_as
    }

    pub fn show_wii(&self) -> bool {
        self.contents.show_wii
    }

    pub fn show_gc(&self) -> bool {
        self.contents.show_gc
    }

    pub fn wii_ip(&self) -> &str {
        &self.contents.wii_ip
    }

    pub fn txt_codes_source(&self) -> TxtCodesSource {
        self.contents.txt_codes_source
    }

    pub fn theme_preference(&self) -> ThemePreference {
        self.contents.theme_preference
    }

    pub fn wii_output_format(&self) -> &str {
        &self.contents.wii_output_format
    }

    pub fn gc_output_format(&self) -> &str {
        &self.contents.gc_output_format
    }

    pub fn preferred_language(&self) -> PreferredLanguage {
        self.contents.preferred_language
    }

    pub fn preferred_language_fallback(&self) -> Option<PreferredLanguage> {
        self.contents.preferred_language_fallback
    }

    pub fn coverfull_hq(&self) -> bool {
        self.contents.coverfull_hq
    }
}

// SETTERS
impl Config {
    pub fn set_always_split(&mut self, always_split: bool) {
        self.contents.always_split = always_split;
    }

    pub fn set_mount_point(&mut self, mount_point: impl Into<PathBuf>) -> bool {
        let mount_point = mount_point.into();
        let is_new = self.contents.known_drives.insert(mount_point.clone());
        self.contents.mount_point = Some(mount_point);
        is_new
    }

    pub fn set_remove_sources_apps(&mut self, remove_sources_apps: bool) {
        self.contents.remove_sources_apps = remove_sources_apps;
    }

    pub fn set_remove_sources_games(&mut self, remove_sources_games: bool) {
        self.contents.remove_sources_games = remove_sources_games;
    }

    pub fn set_scrub_update_partition(&mut self, scrub_update_partition: bool) {
        self.contents.scrub_update_partition = scrub_update_partition;
    }

    pub fn set_sort_by(&mut self, sort_by: SortBy) {
        self.contents.sort_by = sort_by;
    }

    pub fn set_view_as(&mut self, view_as: ViewAs) {
        self.contents.view_as = view_as;
    }

    pub fn set_show_wii(&mut self, show_wii: bool) {
        self.contents.show_wii = show_wii;
    }

    pub fn set_show_gc(&mut self, show_gc: bool) {
        self.contents.show_gc = show_gc;
    }

    pub fn set_wii_ip(&mut self, wii_ip: impl Into<String>) {
        self.contents.wii_ip = wii_ip.into();
    }

    pub fn set_txt_codes_source(&mut self, txt_codes_source: TxtCodesSource) {
        self.contents.txt_codes_source = txt_codes_source;
    }

    pub fn set_theme_preference(&mut self, theme_preference: ThemePreference) {
        self.contents.theme_preference = theme_preference;
    }

    pub fn set_wii_output_format(&mut self, wii_output_format: impl Into<String>) {
        self.contents.wii_output_format = wii_output_format.into();
    }

    pub fn set_gc_output_format(&mut self, gc_output_format: impl Into<String>) {
        self.contents.gc_output_format = gc_output_format.into();
    }

    pub fn set_preferred_language(&mut self, preferred_language: PreferredLanguage) {
        self.contents.preferred_language = preferred_language;
    }

    pub fn set_preferred_language_fallback(
        &mut self,
        preferred_language_fallback: impl Into<Option<PreferredLanguage>>,
    ) {
        self.contents.preferred_language_fallback = preferred_language_fallback.into();
    }

    pub fn set_coverfull_hq(&mut self, coverfull_hq: bool) {
        self.contents.coverfull_hq = coverfull_hq;
    }
}
