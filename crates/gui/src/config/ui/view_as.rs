// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    config::message::ConfigMessage,
    ui::components::dual_toggle::{DualToggleItem, dual_toggle},
};
use iced::Element;
use lucide_icons::Icon;
use twbm_core::config::{Config, contents::ViewAs};

const VIEW_AS_GRID: DualToggleItem<'static, ConfigMessage> = DualToggleItem {
    icon: Icon::Grid,
    desc: "View as grid",
    active: false,
    on_press: ConfigMessage::SetViewAs(ViewAs::Grid),
};

const VIEW_AS_TABLE: DualToggleItem<'static, ConfigMessage> = DualToggleItem {
    icon: Icon::Rows3,
    desc: "View as table",
    active: false,
    on_press: ConfigMessage::SetViewAs(ViewAs::Table),
};

pub fn view_as(config: &Config) -> Element<'_, ConfigMessage> {
    dual_toggle([
        VIEW_AS_GRID.active(config.view_as() == ViewAs::Grid),
        VIEW_AS_TABLE.active(config.view_as() == ViewAs::Table),
    ])
}
