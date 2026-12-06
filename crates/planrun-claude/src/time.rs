//! The log's timestamp: UTC `yyyy-MM-ddTHH:mm:ss.fffZ` (hook-io.md, Log), without a date crate.

use std::time::{SystemTime, UNIX_EPOCH};

/// Now, as the log writes it.
pub(crate) fn now() -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    stamp(u64::try_from(ms).unwrap_or(0))
}

/// `ms` since the Unix epoch as `yyyy-MM-ddTHH:mm:ss.fffZ`.
pub(crate) fn stamp(ms: u64) -> String {
    let (year, month, day) = civil(ms / 86_400_000);
    let secs = (ms / 1000) % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        secs / 3600,
        (secs / 60) % 60,
        secs % 60,
        ms % 1000
    )
}

/// Days since the epoch as (year, month, day): Howard Hinnant's `civil_from_days`.
fn civil(days: u64) -> (i64, i64, i64) {
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamps() {
        assert_eq!(stamp(0), "1970-01-01T00:00:00.000Z");
        // 2026-12-06T10:04:21.971Z
        assert_eq!(stamp(1_796_551_461_971), "2026-12-06T10:04:21.971Z");
        // 2024-02-29T23:59:59.999Z, a leap day
        assert_eq!(stamp(1_709_251_199_999), "2024-02-29T23:59:59.999Z");
    }
}
