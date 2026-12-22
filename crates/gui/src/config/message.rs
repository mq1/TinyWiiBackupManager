// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use std::path::PathBuf;
use twbm_core::config::contents::{
    PreferredLanguage, SortBy, ThemePreference, TxtCodesSource, ViewAs,
};

#[derive(Debug, Clone)]
pub enum ConfigMessage {
    SetMountPoint(PathBuf),
    SetWiiIp(String),
    SetShowWii(bool),
    SetShowGc(bool),
    SetSortBy(SortBy),
    SetViewAs(ViewAs),
    SetAlwaysSplit(bool),
    SetRemoveSourcesGames(bool),
    SetRemoveSourcesApps(bool),
    SetScrubUpdatePartition(bool),
    SetTxtCodesSource(TxtCodesSource),
    SetThemePreference(ThemePreference),
    SetWiiOutputFormat(String),
    SetGcOutputFormat(String),
    SetPreferredLanguage(PreferredLanguage),
    SetPreferredLanguageFallback(Option<PreferredLanguage>),
    SetCoverFullHQ(bool),
    NewMountPoint,
    Write,
    Written(Result<(), String>),
}
