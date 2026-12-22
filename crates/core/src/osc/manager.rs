// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{osc::app::OscApp, util::http::download_file};
use std::{
    collections::HashMap,
    fs,
    path::Path,
    time::{Duration, SystemTime},
};

const CONTENTS_URL: &str = "https://hbb1.oscwii.org/api/v4/contents";

#[derive(Clone, Debug)]
pub struct OscAppList {
    apps: Vec<OscApp>,
    slug_map: HashMap<Box<str>, usize>,
    refreshed: SystemTime,
    search_term: String,
}

#[derive(Debug, Clone)]
pub enum OscAppManager {
    NotLoaded,
    Loading,
    Loaded(OscAppList),
    Errored(String),
}

impl OscAppManager {
    pub fn load(data_dir: &Path, force_refresh: bool) -> OscAppManager {
        let cache_path = data_dir.join("osc-cache.json");

        let is_old = fs::metadata(&cache_path)
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|modified| modified.elapsed().ok())
            .is_none_or(|d| d > Duration::from_hours(24));

        let should_refresh = force_refresh || is_old;

        let res = (move || {
            if should_refresh {
                let new_path = data_dir.join("osc-cache-new.json");
                if download_file(CONTENTS_URL, &new_path).is_ok() {
                    fs::rename(&new_path, &cache_path)?;
                }
            }

            let refreshed = fs::metadata(&cache_path)?.modified()?;

            let contents = fs::read_to_string(&cache_path)?;
            let apps = serde_json::from_str::<Vec<OscApp>>(&contents)?;

            let slug_map = apps
                .iter()
                .enumerate()
                .map(|(i, app)| (app.slug().into(), i))
                .collect();

            let list = OscAppList {
                apps,
                slug_map,
                refreshed,
                search_term: String::default(),
            };

            Ok::<_, anyhow::Error>(list)
        })();

        match res {
            Ok(apps) => OscAppManager::Loaded(apps),
            Err(err) => OscAppManager::Errored(err.to_string()),
        }
    }

    pub fn get_by_slug(&self, slug: &str) -> Option<&OscApp> {
        match self {
            Self::Loaded(osc) => osc.slug_map.get(slug).map(|&i| &osc.apps[i]),
            _ => None,
        }
    }

    fn get_by_slug_mut(&mut self, slug: &str) -> Option<&mut OscApp> {
        match self {
            Self::Loaded(osc) => osc.slug_map.get(slug).map(|&i| &mut osc.apps[i]),
            _ => None,
        }
    }

    pub fn reload_icon(&mut self, slug: &str, data_dir: &Path) {
        if let Some(app) = self.get_by_slug_mut(slug) {
            app.set_icon(data_dir);
        }
    }

    pub fn reload_all_icons(&mut self, data_dir: &Path) {
        if let Self::Loaded(osc) = self {
            for app in &mut osc.apps {
                app.set_icon(data_dir);
            }
        }
    }
}

impl OscAppList {
    pub fn search_term(&self) -> &str {
        &self.search_term
    }

    pub fn set_search_term(&mut self, search_term: String) {
        self.search_term = search_term;
    }

    pub fn iter(&self) -> impl Iterator<Item = &OscApp> {
        self.apps
            .iter()
            .filter(|app| app.matches_search(&self.search_term))
    }

    pub fn last_refresh(&self) -> Duration {
        self.refreshed.elapsed().unwrap_or_default()
    }
}
