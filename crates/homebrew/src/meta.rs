// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use anyhow::{Context, Result};
use serde::Deserialize;
use std::{fs, path::Path};

fn extract_tag<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let rest = xml.match_indices('<').find_map(|(i, _)| {
        let after = xml[i + 1..].strip_prefix(tag)?;
        if !after.starts_with('>') && !after.starts_with(char::is_whitespace) {
            return None;
        }
        let gt = after.find('>')?;
        if after[..gt].ends_with('/') {
            return None;
        }
        Some(&after[gt + 1..])
    })?;

    let end = rest.match_indices("</").find_map(|(i, _)| {
        rest[i + 2..]
            .strip_prefix(tag)?
            .trim_start()
            .strip_prefix('>')?;
        Some(i)
    })?;

    Some(&rest[..end])
}

#[derive(Debug, Clone, Deserialize)]
pub struct HomebrewAppMeta {
    name: Box<str>,
    version: Box<str>,
    coder: Box<str>,
    short_description: Box<str>,
    long_description: Box<str>,
    release_date: Box<str>,
}

impl HomebrewAppMeta {
    pub fn parse(app_path: &Path) -> Result<Self> {
        let path = app_path.join("meta.xml");
        let xml = fs::read_to_string(&path)?;

        let app = extract_tag(&xml, "app").context("<app> not found")?;
        let name = extract_tag(app, "name").context("<name> not found")?;
        let version = extract_tag(app, "version").context("<version> not found")?;
        let coder = extract_tag(app, "coder").unwrap_or_default();
        let short_description = extract_tag(app, "short_description").unwrap_or_default();
        let long_description = extract_tag(app, "long_description").unwrap_or_default();
        let release_date = extract_tag(app, "release_date").unwrap_or_default();

        Ok(Self {
            name: name.into(),
            version: version.into(),
            coder: coder.into(),
            short_description: short_description.into(),
            long_description: long_description.into(),
            release_date: pretty_release_date(release_date),
        })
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

fn pretty_release_date(s: &str) -> Box<str> {
    if s.len() >= 8 {
        let mut buf = String::with_capacity(10);

        buf.push_str(&s[0..4]);
        buf.push('-');
        buf.push_str(&s[4..6]);
        buf.push('-');
        buf.push_str(&s[6..8]);

        buf.into()
    } else {
        s.into()
    }
}
