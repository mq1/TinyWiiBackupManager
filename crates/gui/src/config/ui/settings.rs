// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    config::{Config, message::ConfigMessage},
    ui::components::my_group::my_group,
};
use iced::{
    Element, Length, padding,
    widget::{Column, column, radio, scrollable},
};
use lucide_icons::Icon;
use std::iter::once;
use strum::IntoEnumIterator;
use twbm_common::config_contents::{PreferredLanguage, ThemePreference, TxtCodesSource};

fn setting<T: Eq + Copy>(
    label: &'static str,
    icon: Icon,
    items: impl IntoIterator<Item = (T, &'static str)>,
    active: T,
    on_change: fn(T) -> ConfigMessage,
) -> Element<'static, ConfigMessage> {
    let content = items
        .into_iter()
        .map(|(value, label)| radio(label, value, Some(active), on_change).into())
        .collect::<Column<'_, _>>()
        .spacing(5);

    my_group(label, content).icon(icon).into()
}

pub fn settings(config: &Config) -> Element<'_, ConfigMessage> {
    scrollable(
        column![
            setting(
                "Wii output format",
                Icon::Disc3,
                [("wbfs", "WBFS (Recommended)"), ("iso", "ISO (very large)")],
                &config.contents.wii_output_format,
                |s| ConfigMessage::SetWiiOutputFormat(s.into())
            ),
            setting(
                "GameCube output format",
                Icon::Disc3,
                [
                    ("iso", "ISO (Recommended)"),
                    (
                        "ciso",
                        "CISO (much smaller, slightly slower, less metadata in game loaders)"
                    ),
                ],
                &config.contents.gc_output_format,
                |s| ConfigMessage::SetGcOutputFormat(s.into())
            ),
            setting(
                "Split output",
                Icon::SquareSplitHorizontal,
                [
                    (false, "Only when needed (recommended)"),
                    (true, "Always 4GB-32KB"),
                ],
                config.contents.always_split,
                ConfigMessage::SetAlwaysSplit
            ),
            setting(
                "Remove update partition on WBFS/CISO",
                Icon::FileMinusCorner,
                [
                    (false, "No (recommended)"),
                    (
                        true,
                        "Yes (saves some space; update partition is zeroed, but still there)"
                    ),
                ],
                config.contents.scrub_update_partition,
                ConfigMessage::SetScrubUpdatePartition
            ),
            setting(
                "Delete sources when adding games",
                Icon::Trash,
                [(false, "No (recommended)"), (true, "Yes")],
                config.contents.remove_sources_games,
                ConfigMessage::SetRemoveSourcesGames
            ),
            setting(
                "Delete sources when adding apps",
                Icon::Trash,
                [(false, "No (recommended)"), (true, "Yes")],
                config.contents.remove_sources_apps,
                ConfigMessage::SetRemoveSourcesApps
            ),
            setting(
                "Cheat codes source",
                Icon::Skull,
                [
                    (
                        TxtCodesSource::WebArchive,
                        "geckocodes.org-201909 archive (recommended)"
                    ),
                    (TxtCodesSource::GameHacking, "gamehacking.org (up to date)"),
                    (TxtCodesSource::Rc24, "codes.rc24.xyz"),
                ],
                config.contents.txt_codes_source,
                ConfigMessage::SetTxtCodesSource
            ),
            setting(
                "Theme",
                Icon::SunMoon,
                ThemePreference::iter().map(|l| (l, l.into())),
                config.contents.theme_preference,
                ConfigMessage::SetThemePreference
            ),
            setting(
                "Preferred language for PAL covers",
                Icon::ImageDown,
                PreferredLanguage::iter().map(|l| (l, l.into())),
                config.contents.preferred_language,
                ConfigMessage::SetPreferredLanguage
            ),
            setting(
                "Preferred language for PAL covers (fallback)",
                Icon::ImageDown,
                PreferredLanguage::iter()
                    .map(|l| (Some(l), l.into()))
                    .chain(once((
                        None,
                        "None (skip downloading if the primary language is not available)"
                    ))),
                config.contents.preferred_language_fallback,
                ConfigMessage::SetPreferredLanguageFallback
            ),
            setting(
                "CoverFull quality (for game loaders)",
                Icon::ImageDown,
                [(false, "LQ (default)"), (true, "HQ")],
                config.contents.coverfull_hq,
                ConfigMessage::SetCoverFullHQ
            )
        ]
        .spacing(10)
        .padding(padding::all(10).right(20))
        .width(Length::Fill),
    )
    .into()
}
