//! Times as a card or a row shows them (jiff, the system time zone): the same local day reads
//! `HH:MM`, another day of the same year `dd-mm`, another year `dd-mm-yyyy`. The feed reads them as
//! "3 hours", "1 day" ([`ago`], Lô 17: one short style) and groups its rows under "Older", "Yesterday"
//! and "Today" ([`bucket`]); a row's accessible name says the day with its date ([`day_label`]). The daemon speaks RFC 3339 UTC; a stamp that does not parse reads
//! as nothing, never as a wrong time.

use std::str::FromStr;

use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use crate::i18n::{t, t_args};

/// Parses an RFC 3339 stamp.
pub fn parse(stamp: &str) -> Option<Timestamp> {
    Timestamp::from_str(stamp).ok()
}

/// Now, as a [`Timestamp`].
pub fn now() -> Timestamp {
    Timestamp::now()
}

/// `stamp` for a reader in `zone`, relative to `now`; `None` when it does not parse.
pub fn when_in(stamp: &str, now: Timestamp, zone: &TimeZone) -> Option<String> {
    let at: ZonedDateTime = parse(stamp)?.to_zoned_datetime(zone.clone());
    let today: ZonedDateTime = now.to_zoned_datetime(zone.clone());
    Some(if at.date() == today.date() {
        format!("{:02}:{:02}", at.hour(), at.minute())
    } else if at.year() == today.year() {
        format!("{:02}-{:02}", at.day(), at.month())
    } else {
        format!("{:02}-{:02}-{:04}", at.day(), at.month(), at.year())
    })
}

/// [`when_in`] for the system time zone.
pub fn when(stamp: &str, now: Timestamp) -> Option<String> {
    when_in(stamp, now, &TimeZone::system())
}

/// How long ago something was, before it is put in words: a unit and a count, or the date of a week
/// and more back. The words are chosen when it is read ([`Ago::short`], [`Ago::said`]), never when it
/// is counted, so a change of language reads at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ago {
    /// Under a minute (and a stamp ahead of now).
    Now,
    Minutes(i64),
    Hours(i64),
    Days(i64),
    /// A week and more: the date as [`when_in`] writes it.
    Date(String),
}

impl Ago {
    /// The short style a row shows (Lô 17): "just now", "N minutes", "N hours", "N days", else the date.
    pub fn short(&self) -> String {
        match self {
            Self::Now => t("workspace.time.ago.now").to_owned(),
            Self::Minutes(n) => t_args("workspace.time.ago.minutes", &[("count", &n.to_string())]),
            Self::Hours(n) => t_args("workspace.time.ago.hours", &[("count", &n.to_string())]),
            Self::Days(n) => t_args("workspace.time.ago.days", &[("count", &n.to_string())]),
            Self::Date(date) => date.clone(),
        }
    }

    /// The same as it is said aloud ("N hours ago"): "just now" and a date are said as they are.
    pub fn said(&self) -> String {
        match self {
            Self::Minutes(n) => t_args(
                "workspace.time.ago_said.minutes",
                &[("count", &n.to_string())],
            ),
            Self::Hours(n) => t_args(
                "workspace.time.ago_said.hours",
                &[("count", &n.to_string())],
            ),
            Self::Days(n) => t_args("workspace.time.ago_said.days", &[("count", &n.to_string())]),
            Self::Now | Self::Date(_) => self.short(),
        }
    }
}

/// How long ago `stamp` was, for a reader in `zone`, as [`ago_in`] counts it.
pub fn elapsed_in(stamp: &str, now: Timestamp, zone: &TimeZone) -> Option<Ago> {
    let at = parse(stamp)?;
    let seconds = now.as_second() - at.as_second();
    Some(match seconds {
        ..60 => Ago::Now,
        60..3_600 => Ago::Minutes(seconds / 60),
        3_600..86_400 => Ago::Hours(seconds / 3_600),
        86_400..604_800 => Ago::Days(seconds / 86_400),
        _ => Ago::Date(when_in(stamp, now, zone)?),
    })
}

/// [`elapsed_in`] for the system time zone.
pub fn elapsed(stamp: &str, now: Timestamp) -> Option<Ago> {
    elapsed_in(stamp, now, &TimeZone::system())
}

/// How long ago `stamp` was, for a reader in `zone`, in one short style (Lô 17): "just now" under a
/// minute (and for a stamp ahead of `now`, a clock that is slightly off), "N minutes", "N hours" under a
/// day, "N days" from one day to six, then the date as [`when_in`] writes it (a week and more:
/// `dd-mm`, `dd-mm-yyyy` in another year). Counted from the moments, not the calendar: "yesterday" is
/// the heading's word ([`Bucket`]), the time at the right of a row is how long ago.
pub fn ago_in(stamp: &str, now: Timestamp, zone: &TimeZone) -> Option<String> {
    elapsed_in(stamp, now, zone).map(|ago| ago.short())
}

/// [`ago_in`] for the system time zone.
pub fn ago(stamp: &str, now: Timestamp) -> Option<String> {
    ago_in(stamp, now, &TimeZone::system())
}

/// The heading of the day `stamp` falls on for a reader in `zone`: "Today", "Yesterday", else
/// `dd-mm-yyyy`.
pub fn day_label_in(stamp: &str, now: Timestamp, zone: &TimeZone) -> Option<String> {
    let at = parse(stamp)?.to_zoned_datetime(zone.clone()).date();
    let today = now.to_zoned_datetime(zone.clone()).date();
    Some(if at == today {
        t("workspace.time.today").to_owned()
    } else if today.until(at).ok()?.get_days() == -1 {
        t("workspace.time.yesterday").to_owned()
    } else {
        format!("{:02}-{:02}-{:04}", at.day(), at.month(), at.year())
    })
}

/// When something was made, as a sentence's end (Lô 21, the thread's opening line): "today at
/// 14:02", "yesterday at 09:30", else "on 20-11-2026 at 08:30"; `None` when the stamp does not parse.
pub fn made_in(stamp: &str, now: Timestamp, zone: &TimeZone) -> Option<String> {
    let at = parse(stamp)?.to_zoned_datetime(zone.clone());
    let clock = format!("{:02}:{:02}", at.hour(), at.minute());
    Some(match bucket_in(stamp, now, zone)? {
        Bucket::Today => t_args("workspace.time.made.today", &[("clock", &clock)]),
        Bucket::Yesterday => t_args("workspace.time.made.yesterday", &[("clock", &clock)]),
        Bucket::Older => {
            let date = format!("{:02}-{:02}-{:04}", at.day(), at.month(), at.year());
            t_args(
                "workspace.time.made.date",
                &[("date", &date), ("clock", &clock)],
            )
        }
    })
}

/// [`made_in`] for the system time zone.
pub fn made(stamp: &str, now: Timestamp) -> Option<String> {
    made_in(stamp, now, &TimeZone::system())
}

/// [`day_label_in`] for the system time zone.
pub fn day_label(stamp: &str, now: Timestamp) -> Option<String> {
    day_label_in(stamp, now, &TimeZone::system())
}

/// The group a feed row stands in, by the day it was made (Lô 17, as the Rune opencode demo's
/// "Today", "Yesterday", "Older"): the rows are oldest first, so the groups come in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bucket {
    Older,
    Yesterday,
    Today,
}

impl Bucket {
    /// The heading over the group.
    pub fn label(self) -> &'static str {
        match self {
            Self::Older => t("workspace.time.older"),
            Self::Yesterday => t("workspace.time.yesterday"),
            Self::Today => t("workspace.time.today"),
        }
    }
}

/// The [`Bucket`] of `stamp` for a reader in `zone`: today, yesterday, or older. A stamp ahead of
/// `now` is today; one that does not parse has none.
pub fn bucket_in(stamp: &str, now: Timestamp, zone: &TimeZone) -> Option<Bucket> {
    let at = parse(stamp)?.to_zoned_datetime(zone.clone()).date();
    let today = now.to_zoned_datetime(zone.clone()).date();
    Some(match today.until(at).ok()?.get_days() {
        0.. => Bucket::Today,
        -1 => Bucket::Yesterday,
        _ => Bucket::Older,
    })
}

/// [`bucket_in`] for the system time zone.
pub fn bucket(stamp: &str, now: Timestamp) -> Option<Bucket> {
    bucket_in(stamp, now, &TimeZone::system())
}

/// Whether `a` is later than `b` (both RFC 3339); a stamp that does not parse is never later.
pub fn later(a: &str, b: &str) -> bool {
    match (parse(a), parse(b)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(name: &str) -> TimeZone {
        TimeZone::get(name).unwrap_or(TimeZone::UTC)
    }

    #[test]
    fn same_day_reads_the_clock_other_days_the_date() {
        let now = parse("2026-12-02T10:00:00Z").expect("now");
        let utc = TimeZone::UTC;
        assert_eq!(
            when_in("2026-12-02T03:05:00Z", now, &utc).as_deref(),
            Some("03:05")
        );
        assert_eq!(
            when_in("2026-12-01T23:59:00Z", now, &utc).as_deref(),
            Some("01-12")
        );
        assert_eq!(
            when_in("2025-12-31T12:00:00Z", now, &utc).as_deref(),
            Some("31-12-2025")
        );
        assert_eq!(when_in("không phải giờ", now, &utc), None);
    }

    #[test]
    fn the_day_is_the_readers_not_utc() {
        // 17:30 UTC on the 1st is 00:30 on the 2nd in Ho Chi Minh City: today for a reader there.
        let now = parse("2026-12-02T03:00:00Z").expect("now");
        let hcm = zone("Asia/Ho_Chi_Minh");
        if hcm != TimeZone::UTC {
            assert_eq!(
                when_in("2026-12-01T17:30:00Z", now, &hcm).as_deref(),
                Some("00:30")
            );
        }
    }

    #[test]
    fn ago_reads_minutes_hours_days_then_the_date_in_one_short_style() {
        let now = parse("2026-12-02T10:00:00Z").expect("now");
        let utc = TimeZone::UTC;
        let ago = |stamp: &str| ago_in(stamp, now, &utc);
        assert_eq!(ago("2026-12-02T09:59:30Z").as_deref(), Some("just now"));
        assert_eq!(ago("2026-12-02T10:00:30Z").as_deref(), Some("just now"));
        assert_eq!(ago("2026-12-02T09:59:00Z").as_deref(), Some("1 minute"));
        assert_eq!(ago("2026-12-02T09:58:00Z").as_deref(), Some("2 minutes"));
        assert_eq!(ago("2026-12-02T09:00:00Z").as_deref(), Some("1 hour"));
        assert_eq!(ago("2026-12-02T00:10:00Z").as_deref(), Some("9 hours"));
        // Counted from the moments: across midnight but under a day is still hours, and a day is 24 h.
        assert_eq!(ago("2026-12-01T23:30:00Z").as_deref(), Some("10 hours"));
        assert_eq!(ago("2026-12-01T10:30:00Z").as_deref(), Some("23 hours"));
        assert_eq!(ago("2026-12-01T10:00:00Z").as_deref(), Some("1 day"));
        assert_eq!(ago("2026-11-30T20:00:00Z").as_deref(), Some("1 day"));
        assert_eq!(ago("2026-11-26T11:00:00Z").as_deref(), Some("5 days"));
        assert_eq!(ago("2026-11-26T10:00:00Z").as_deref(), Some("6 days"));
        // A week and more: the date.
        assert_eq!(ago("2026-11-25T10:00:00Z").as_deref(), Some("25-11"));
        assert_eq!(ago("2026-11-20T08:00:00Z").as_deref(), Some("20-11"));
        assert_eq!(ago("2025-11-25T20:00:00Z").as_deref(), Some("25-11-2025"));
        assert_eq!(ago("không phải giờ"), None);
    }

    #[test]
    fn made_says_the_day_and_the_clock_of_the_reader() {
        let now = parse("2026-12-03T07:30:00Z").expect("now");
        let hcm = zone("Asia/Ho_Chi_Minh");
        let utc = TimeZone::UTC;
        assert_eq!(
            made_in("2026-12-03T07:02:00Z", now, &utc).as_deref(),
            Some("today at 07:02")
        );
        assert_eq!(
            made_in("2026-12-02T23:59:00Z", now, &utc).as_deref(),
            Some("yesterday at 23:59")
        );
        assert_eq!(
            made_in("2026-11-20T08:30:00Z", now, &utc).as_deref(),
            Some("on 20-11-2026 at 08:30")
        );
        if hcm != TimeZone::UTC {
            // 07:02 UTC is 14:02 in Ho Chi Minh City, the owner's "today at 14:02".
            assert_eq!(
                made_in("2026-12-03T07:02:00Z", now, &hcm).as_deref(),
                Some("today at 14:02")
            );
        }
        assert_eq!(made_in("không phải giờ", now, &utc), None);
    }

    #[test]
    fn buckets_are_today_yesterday_then_older_by_the_readers_day() {
        let now = parse("2026-12-02T10:00:00Z").expect("now");
        let utc = TimeZone::UTC;
        let of = |stamp: &str| bucket_in(stamp, now, &utc);
        assert_eq!(of("2026-12-02T00:00:00Z"), Some(Bucket::Today));
        assert_eq!(
            of("2026-12-02T23:00:00Z"),
            Some(Bucket::Today),
            "ahead of now"
        );
        assert_eq!(of("2026-12-01T23:59:59Z"), Some(Bucket::Yesterday));
        assert_eq!(of("2026-12-01T00:00:00Z"), Some(Bucket::Yesterday));
        assert_eq!(of("2026-11-30T23:59:59Z"), Some(Bucket::Older));
        assert_eq!(of("2025-01-05T12:00:00Z"), Some(Bucket::Older));
        assert_eq!(of("không phải giờ"), None);
        assert_eq!(
            [Bucket::Older, Bucket::Yesterday, Bucket::Today].map(Bucket::label),
            ["Older", "Yesterday", "Today"]
        );
        // The day is the reader's, not UTC: 17:30 UTC on the 1st is the 2nd in Ho Chi Minh City.
        let early = parse("2026-12-02T03:00:00Z").expect("now");
        let hcm = zone("Asia/Ho_Chi_Minh");
        if hcm != TimeZone::UTC {
            assert_eq!(
                bucket_in("2026-12-01T17:30:00Z", early, &hcm),
                Some(Bucket::Today)
            );
        }
        assert_eq!(
            bucket_in("2026-12-01T17:30:00Z", early, &utc),
            Some(Bucket::Yesterday)
        );
    }

    #[test]
    fn day_labels_are_today_yesterday_then_the_date_with_the_year() {
        let now = parse("2026-12-02T10:00:00Z").expect("now");
        let utc = TimeZone::UTC;
        let label = |stamp: &str| day_label_in(stamp, now, &utc);
        assert_eq!(label("2026-12-02T00:00:00Z").as_deref(), Some("Today"));
        assert_eq!(label("2026-12-01T23:59:59Z").as_deref(), Some("Yesterday"));
        assert_eq!(label("2026-11-30T12:00:00Z").as_deref(), Some("30-11-2026"));
        assert_eq!(label("2025-01-05T12:00:00Z").as_deref(), Some("05-01-2025"));
        assert_eq!(label("x"), None);
    }

    #[test]
    fn the_day_of_a_label_is_the_readers_not_utc() {
        // 17:30 UTC on the 1st is the 2nd in Ho Chi Minh City: "Today" there, "Yesterday" in UTC.
        let now = parse("2026-12-02T03:00:00Z").expect("now");
        let hcm = zone("Asia/Ho_Chi_Minh");
        if hcm != TimeZone::UTC {
            assert_eq!(
                day_label_in("2026-12-01T17:30:00Z", now, &hcm).as_deref(),
                Some("Today")
            );
        }
        assert_eq!(
            day_label_in("2026-12-01T17:30:00Z", now, &TimeZone::UTC).as_deref(),
            Some("Yesterday")
        );
    }

    #[test]
    fn later_compares_instants_not_text() {
        assert!(later("2026-12-02T10:00:00.5Z", "2026-12-02T10:00:00Z"));
        assert!(!later("2026-12-02T10:00:00Z", "2026-12-02T10:00:00Z"));
        assert!(!later("x", "2026-12-02T10:00:00Z"));
    }
}
