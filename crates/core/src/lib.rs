// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

pub mod config;
pub mod data_dir;
pub mod drive_info;
pub mod games;
pub mod homebrew;
pub mod osc;
pub mod toolbox;
pub mod util;
pub mod wiiload;

#[cfg(feature = "check-for-updates")]
pub mod updates;
