// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{message::Message, ui::components::row_button::row_button};
use iced::{
    Element, Length, padding,
    widget::{row, rule, space, text},
};
use lucide_icons::Icon;
use twbm_core::homebrew::app::HomebrewApp;
use twbm_core::osc::app::OscApp;

pub fn osc_app_row<'a>(
    app: &'a OscApp,
    homebrew_app: Option<&'a HomebrewApp>,
) -> Element<'a, Message> {
    let install_btn = match homebrew_app {
        Some(homebrew_app) if homebrew_app.meta().version() == app.version() => row_button(
            Icon::CloudDownload,
            "Latest version is already installed",
            None::<fn() -> Message>,
        ),

        _ => row_button(
            Icon::CloudDownload,
            "Install",
            Some(|| Message::InstallOscApp(app.clone())),
        ),
    };

    row![
        text!("{} ({})", app.name(), app.version()),
        space::horizontal(),
        text!("{}", app.size()),
        rule::vertical(1),
        install_btn,
        row_button(
            Icon::Info,
            "App info",
            Some(|| Message::OpenOscAppInfo(app.clone()))
        ),
        row_button(
            Icon::MonitorUp,
            "Send via Wiiload",
            Some(|| Message::SendOscAppViaWiiload(app.clone()))
        ),
    ]
    .spacing(5)
    .height(Length::Shrink)
    .padding(padding::all(2).left(5))
    .into()
}
