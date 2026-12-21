// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    message::Message,
    state::AppState,
    ui::{
        components::{
            my_card::my_card, osc_app_card::osc_app_card, osc_app_row::osc_app_row,
            osc_apps_titlebar::osc_apps_titlebar,
        },
        pages::{errored::errored, loading::loading},
    },
};
use iced::{
    Element, Length, padding,
    widget::{Column, Row, column, container, rule, scrollable},
};
use itertools::Itertools;
use twbm_common::config_contents::ViewAs;
use twbm_osc::manager::OscAppManager;

pub fn osc_apps(state: &AppState) -> Element<'_, Message> {
    match &state.osc {
        OscAppManager::NotLoaded | OscAppManager::Loading => loading(),
        OscAppManager::Errored(e) => errored(e),
        OscAppManager::Loaded(apps) => {
            let content: Element<'_, Message> = match state.config.contents.view_as {
                ViewAs::Grid => apps
                    .iter()
                    .map(|app| osc_app_card(app, state.homebrew.get_by_dirname(app.slug())))
                    .collect::<Row<'_, _>>()
                    .spacing(10)
                    .wrap()
                    .into(),

                ViewAs::Table => my_card(
                    apps.iter()
                        .map(|app| osc_app_row(app, state.homebrew.get_by_dirname(app.slug())))
                        .intersperse_with(|| rule::horizontal(1).into())
                        .collect::<Column<'_, _>>(),
                )
                .padding(0)
                .into(),
            };

            column![
                osc_apps_titlebar(apps, state),
                scrollable(container(content).padding(padding::all(10).right(20).top(0)))
                    .width(Length::Fill),
            ]
            .into()
        }
    }
}
