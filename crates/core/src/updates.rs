// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::util::http::{get_string, timeout::GENERIC_API};
use semver::Version;

const fn parse_u64(s: &str) -> u64 {
    match u64::from_str_radix(s, 10) {
        Ok(v) => v,
        Err(_) => panic!("invalid CARGO_PKG_VERSION component"),
    }
}

const CURRENT_VERSION: Version = Version::new(
    parse_u64(env!("CARGO_PKG_VERSION_MAJOR")),
    parse_u64(env!("CARGO_PKG_VERSION_MINOR")),
    parse_u64(env!("CARGO_PKG_VERSION_PATCH")),
);

const LATEST_VERSION_URL: Option<&str> = {
    match option_env!("TWBM_LATEST_VERSION_URL") {
        Some(url) if !url.is_empty() => Some(url),
        _ => None,
    }
};

#[derive(Debug, Clone)]
pub enum UpdatesManager {
    Loading,
    NoUpdateAvailable,
    UpdateAvailable(Version),
    Errored(String),
}

impl UpdatesManager {
    pub fn check() -> Self {
        let Some(url) = LATEST_VERSION_URL else {
            return Self::NoUpdateAvailable;
        };

        if std::env::var("TWBM_DISABLE_UPDATES").is_ok_and(|v| v == "1") {
            return Self::NoUpdateAvailable;
        }

        let resp = match get_string(url, GENERIC_API) {
            Ok(s) => s,
            Err(e) => return Self::Errored(e.to_string()),
        };

        let trimmed = resp.trim();
        let version_s = trimmed.strip_prefix('v').unwrap_or(trimmed);

        let version = match Version::parse(version_s) {
            Ok(v) => v,
            Err(e) => return Self::Errored(e.to_string()),
        };

        if version > CURRENT_VERSION {
            Self::UpdateAvailable(version)
        } else {
            Self::NoUpdateAvailable
        }
    }
}
