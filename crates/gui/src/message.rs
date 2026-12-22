// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    config::message::ConfigMessage, long_operation::message::LongOperationsMessage,
    notifications::notification::Notification, ui::pages::Page,
};
use std::{ffi::OsString, path::PathBuf};
use twbm_core::{
    config::Config,
    drive_info::DriveInfoState,
    games::{game::Game, import_entry::ImportEntry, manager::GameManager},
    homebrew::{app::HomebrewApp, manager::HomebrewAppManager},
    osc::{app::OscApp, manager::OscAppManager},
    toolbox::ToolboxItem,
};
use wii_disc_info::game_id::GameID;

#[cfg(feature = "check-for-updates")]
use twbm_core::updates::UpdatesManager;

#[derive(Debug, Clone)]
pub enum Message {
    Config(ConfigMessage),
    LongOperations(LongOperationsMessage),

    NoOp,
    NavigateTo(Page),
    PickMountPoint,
    MountPointPicked(PathBuf),
    RefreshGamesAndApps,
    Notify(Notification),
    CloseNotification(usize),
    GotConfig(Config),
    GotGames(GameManager),
    GotHomebrew(HomebrewAppManager),
    GotDrive(DriveInfoState),
    Open(OsString),
    OpenGameInfo(Game),
    OpenHomebrewAppInfo(Box<HomebrewApp>),
    CloseModal,
    GotDiscInfo(wii_disc_info::Meta),
    AskDeleteDir(PathBuf),
    DeleteDir(PathBuf),
    DirDeleted(Result<(), String>),
    PickHomebrewApps,
    ImportHomebrewApps(Vec<PathBuf>),
    HomebrewAppsImported(usize),
    CalcGameSha1(Game),
    PickGames,
    PickGamesRecursively,
    PickedGames(Vec<ImportEntry>),
    CancelImport(usize),
    CancelAllImports,
    ToggleAnimationState,
    ReloadCover(GameID),
    ReloadOscIcon(Box<str>),
    SearchGames(String),
    ToggleShowWii(bool),
    ToggleShowNgc(bool),
    SearchHomebrewApps(String),
    PickExportDest(Game),
    ExportGame(Game, PathBuf),
    RunTool(&'static ToolboxItem),
    PickFileToSendViaWiiload,
    SendViaWiiload(PathBuf),
    SendOscAppViaWiiload(OscApp),
    RefreshOscContents,
    GotOsc(OscAppManager),
    SearchOscApps(String),
    OpenOscAppInfo(OscApp),
    InstallOscApp(OscApp),
    OscAppInstalled(Result<Box<str>, String>),
    DownloadTxtCodes(Game),
    PickGameToConvert,
    ConvertGame(PathBuf, PathBuf),
    TriggerImport,
    FileDropped(PathBuf),
    GotUpdatePartitionCheckResult(bool),
    AskConfirmScrub(Game),
    Scrub(Game),

    #[cfg(feature = "check-for-updates")]
    GotUpdates(UpdatesManager),
}
