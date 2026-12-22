// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::config::message::ConfigMessage;
use iced::Task;
use smol::unblock;
use twbm_core::config::Config;

fn write(config: &Config) -> Task<ConfigMessage> {
    let config = config.clone();

    Task::perform(
        unblock(move || config.write().map_err(|e| e.to_string())),
        ConfigMessage::Written,
    )
}

pub fn update_config(config: &mut Config, message: ConfigMessage) -> Task<ConfigMessage> {
    match message {
        ConfigMessage::SetMountPoint(path) => {
            let is_new = if config.set_mount_point(path) {
                Task::done(ConfigMessage::NewMountPoint)
            } else {
                Task::none()
            };

            Task::batch([write(config), is_new])
        }
        ConfigMessage::SetWiiIp(ip) => {
            config.set_wii_ip(ip);
            Task::none()
        }
        ConfigMessage::SetShowWii(show) => {
            config.set_show_wii(show);
            write(config)
        }
        ConfigMessage::SetShowGc(show) => {
            config.set_show_gc(show);
            write(config)
        }
        ConfigMessage::SetSortBy(sort_by) => {
            config.set_sort_by(sort_by);
            write(config)
        }
        ConfigMessage::SetViewAs(view_as) => {
            config.set_view_as(view_as);
            write(config)
        }
        ConfigMessage::SetAlwaysSplit(split) => {
            config.set_always_split(split);
            write(config)
        }
        ConfigMessage::SetRemoveSourcesGames(remove) => {
            config.set_remove_sources_games(remove);
            write(config)
        }
        ConfigMessage::SetRemoveSourcesApps(remove) => {
            config.set_remove_sources_apps(remove);
            write(config)
        }
        ConfigMessage::SetScrubUpdatePartition(scrub) => {
            config.set_scrub_update_partition(scrub);
            write(config)
        }
        ConfigMessage::SetTxtCodesSource(source) => {
            config.set_txt_codes_source(source);
            write(config)
        }
        ConfigMessage::SetThemePreference(pref) => {
            config.set_theme_preference(pref);
            write(config)
        }
        ConfigMessage::SetWiiOutputFormat(format) => {
            config.set_wii_output_format(format);
            write(config)
        }
        ConfigMessage::SetGcOutputFormat(format) => {
            config.set_gc_output_format(format);
            write(config)
        }
        ConfigMessage::SetPreferredLanguage(language) => {
            config.set_preferred_language(language);
            write(config)
        }
        ConfigMessage::SetPreferredLanguageFallback(language) => {
            config.set_preferred_language_fallback(language);
            write(config)
        }
        ConfigMessage::SetCoverFullHQ(hq) => {
            config.set_coverfull_hq(hq);
            write(config)
        }
        ConfigMessage::Write => write(config),
        ConfigMessage::Written(_) => Task::none(), // handled in State::update
        ConfigMessage::NewMountPoint => Task::none(), // handled in State::update
    }
}
