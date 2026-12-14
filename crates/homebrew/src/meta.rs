// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use anyhow::Result;
use serde::{Deserialize, Deserializer};
use serde_roxmltree::Options;
use std::{borrow::Cow, fs, path::Path};

#[derive(Debug, Clone, Deserialize)]
pub struct HomebrewAppMeta {
    name: Box<str>,
    version: Box<str>,

    #[serde(default)]
    coder: Box<str>,
    #[serde(default)]
    short_description: Box<str>,
    #[serde(default)]
    long_description: Box<str>,
    #[serde(default, deserialize_with = "parse_release_date")]
    release_date: Box<str>,
}

impl HomebrewAppMeta {
    pub fn parse(app_path: &Path) -> Result<Self> {
        let path = app_path.join("meta.xml");
        let raw = fs::read_to_string(&path)?;
        let meta = serde_roxmltree::defaults().prefix_attr().from_str(&raw)?;

        Ok(meta)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn release_date(&self) -> &str {
        &self.release_date
    }

    pub fn coder(&self) -> &str {
        &self.coder
    }

    pub fn short_description(&self) -> &str {
        &self.short_description
    }

    pub fn long_description(&self) -> &str {
        &self.long_description
    }
}

fn parse_release_date<'de, D>(deserializer: D) -> Result<Box<str>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Cow<'de, str> = Deserialize::deserialize(deserializer)?;

    if s.len() >= 8 {
        let mut buf = String::with_capacity(10);
        buf.push_str(&s[0..4]);
        buf.push('-');
        buf.push_str(&s[4..6]);
        buf.push('-');
        buf.push_str(&s[6..8]);
        Ok(buf.into())
    } else {
        Ok(s.into())
    }
}
