// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    config::ui::wii_ip::wii_ip,
    message::Message,
    ui::components::{my_button::my_button, my_group::my_group},
};
use iced::{
    Element,
    widget::{column, row, space},
};
use lucide_icons::Icon;
use twbm_core::config::Config;

pub fn wiiload(config: &Config) -> Element<'_, Message> {
    my_group(
        "Wiiload",
        column![
            "Wiiload is a method of loading .dol and .elf files over the network.\nAlso, you can use Wiiload to install homebrew applications directly onto your SD card.\nIf the icon in the very bottom right of the Homebrew Channel is lit up, it should work for you.\nPressing the home button in the Homebrew Channel will reveal your Wii's IP.",
            row![
                my_button()
                    .icon(Icon::FileUp)
                    .label("Choose a zip/dol/elf")
                    .on_press(Message::PickFileToSendViaWiiload),
                space::horizontal(),
                wii_ip(config).map(Message::Config),
            ]
        ]
        .spacing(10)
    )
    .icon(Icon::MonitorUp)
    .into()
}
