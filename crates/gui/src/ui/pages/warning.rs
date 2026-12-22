// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use iced::{
    Alignment, Element, Length,
    widget::{container, row, text, text::IntoFragment},
};
use lucide_icons::iced::icon_triangle_alert;

pub fn warning<'a, Msg: 'a>(w: impl IntoFragment<'a>) -> Element<'a, Msg> {
    container(
        row![icon_triangle_alert(), text(w)]
            .spacing(5)
            .align_y(Alignment::Center),
    )
    .center(Length::Fill)
    .into()
}
