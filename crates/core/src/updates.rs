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

const URL: &str =
    "https://github.com/mq1/TinyWiiBackupManager/releases/latest/download/version.txt";

#[derive(Debug, Clone)]
pub enum UpdatesManager {
    Loading,
    NoUpdateAvailable,
    UpdateAvailable(Version),
    Errored(String),
}

impl UpdatesManager {
    pub fn check() -> Self {
        if std::env::var("TWBM_DISABLE_UPDATES").is_ok_and(|v| v == "1") {
            return Self::NoUpdateAvailable;
        }

        let res = get_string(URL, GENERIC_API).and_then(|s| {
            let s = s.trim();
            let v = Version::parse(s.strip_prefix('v').unwrap_or(s))?;
            Ok(v)
        });

        match res {
            Ok(v) if v > CURRENT_VERSION => Self::UpdateAvailable(v),
            Ok(_) => Self::NoUpdateAvailable,
            Err(e) => Self::Errored(e.to_string()),
        }
    }
}
