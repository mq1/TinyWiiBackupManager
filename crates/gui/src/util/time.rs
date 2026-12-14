// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use std::{fmt, time::Duration};

pub fn pretty_date(timestamp: i64) -> impl fmt::Display {
    let z = timestamp.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);

    fmt::from_fn(move |f| write!(f, "{year:04}-{m:02}-{d:02}"))
}

pub fn pretty_datetime(timestamp: i64) -> impl fmt::Display {
    let date = pretty_date(timestamp);
    let secs_of_day = timestamp.rem_euclid(86_400);
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;

    fmt::from_fn(move |f| write!(f, "{date} {hour:02}:{minute:02}:{second:02}",))
}

pub fn pretty_duration(duration: Duration) -> impl fmt::Display {
    let total_secs = duration.as_secs();
    let days = total_secs / 86_400;
    let hours = (total_secs % 86_400) / 3_600;
    let mins = (total_secs % 3_600) / 60;
    let secs = total_secs % 60;

    fmt::from_fn(move |f| {
        if days > 0 {
            write!(f, "{days}d {hours}h")
        } else if hours > 0 {
            write!(f, "{hours}h {mins}m")
        } else if mins > 0 {
            write!(f, "{mins}m {secs}s")
        } else {
            write!(f, "{secs}s")
        }
    })
}
