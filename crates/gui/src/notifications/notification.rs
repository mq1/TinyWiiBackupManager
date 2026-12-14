// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::util::time::pretty_datetime;
use std::{
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationLevel {
    Info,
    Warning,
    Error,
    Success,
}

impl NotificationLevel {
    pub fn into_str(self) -> &'static str {
        match self {
            NotificationLevel::Info => "Info",
            NotificationLevel::Warning => "Warning",
            NotificationLevel::Error => "Error",
            NotificationLevel::Success => "Success",
        }
    }
}

impl fmt::Display for NotificationLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.into_str().fmt(f)
    }
}

#[derive(Debug, Clone)]
pub struct Notification {
    label: Box<str>,
    level: NotificationLevel,
    created: SystemTime,
}

impl Notification {
    pub fn info(label: impl ToString) -> Self {
        Self {
            label: label.to_string().into_boxed_str(),
            level: NotificationLevel::Info,
            created: SystemTime::now(),
        }
    }

    pub fn warning(label: impl ToString) -> Self {
        Self {
            label: label.to_string().into_boxed_str(),
            level: NotificationLevel::Warning,
            created: SystemTime::now(),
        }
    }

    pub fn error(label: impl ToString) -> Self {
        Self {
            label: label.to_string().into_boxed_str(),
            level: NotificationLevel::Error,
            created: SystemTime::now(),
        }
    }

    pub fn success(label: impl ToString) -> Self {
        Self {
            label: label.to_string().into_boxed_str(),
            level: NotificationLevel::Success,
            created: SystemTime::now(),
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn level(&self) -> NotificationLevel {
        self.level
    }
}

impl std::fmt::Display for Notification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Ok(d) = self.created.duration_since(UNIX_EPOCH) {
            write!(f, "{} > ", pretty_datetime(d.as_secs() as i64))?;
        }

        write!(f, "[{}] {}", self.level, self.label)
    }
}

impl<S: ToString, E: ToString> From<std::result::Result<S, E>> for Notification {
    fn from(result: anyhow::Result<S, E>) -> Self {
        match result {
            Ok(label) => Notification::success(label),
            Err(e) => Notification::error(e),
        }
    }
}

impl From<anyhow::Error> for Notification {
    fn from(e: anyhow::Error) -> Self {
        Notification::error(e)
    }
}
