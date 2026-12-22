// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    message::Message,
    ui::components::{my_button::my_button, my_card::my_card},
};
use iced::{
    Alignment, Element,
    widget::{column, image, row, space, text, tooltip},
};
use iced_palace::widget::ellipsized_text;
use lucide_icons::{Icon, iced::icon_tag};
use twbm_core::homebrew::app::HomebrewApp;
use twbm_core::osc::app::OscApp;

pub fn osc_app_card<'a>(
    app: &'a OscApp,
    homebrew_app: Option<&'a HomebrewApp>,
) -> Element<'a, Message> {
    let icon: Element<'_, Message> = match app.icon() {
        Some(icon) => image(icon).height(96).into(),
        None => space().height(96).into(),
    };

    let install_btn = match homebrew_app {
        Some(homebrew_app) if homebrew_app.meta().version() == app.version() => tooltip(
            my_button::<'_, Message>().icon(Icon::CloudDownload),
            my_card("Latest version is already installed"),
            tooltip::Position::Bottom,
        ),
        _ => tooltip(
            my_button()
                .icon(Icon::CloudDownload)
                .on_press_with(|| Message::InstallOscApp(app.clone())),
            my_card("Install"),
            tooltip::Position::Bottom,
        ),
    };

    my_card(
        column![
            row![
                icon_tag(),
                ellipsized_text(app.version())
                    .wrapping(text::Wrapping::None)
                    .width(60),
                space::horizontal(),
                text!("{}", app.size()).wrapping(text::Wrapping::None)
            ]
            .spacing(5),
            icon,
            ellipsized_text(app.name()).wrapping(text::Wrapping::None),
            row![
                my_button()
                    .label("Info")
                    .icon(Icon::Info)
                    .expand_width()
                    .on_press_with(|| Message::OpenOscAppInfo(app.clone())),
                install_btn,
                tooltip(
                    my_button()
                        .icon(Icon::MonitorUp)
                        .on_press_with(|| Message::SendOscAppViaWiiload(app.clone())),
                    my_card("Send via Wiiload"),
                    tooltip::Position::Bottom
                )
            ]
            .spacing(5)
        ]
        .align_x(Alignment::Center)
        .padding(5)
        .spacing(10),
    )
    .width(169.5)
    .into()
}
