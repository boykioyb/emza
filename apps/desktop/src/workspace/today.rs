//! The date a new group is named with: today's local date as `dd-mm-yyyy` (the day the work belongs
//! to: a group per day stands in for a thread per day, with its tasks as the group's threads, ADR-0027).
//! The time zone is the system's; where it cannot be read `jiff` falls back to UTC, and the user can
//! edit the name before it is created anyway.

use jiff::civil::Date;

/// `dd-mm-yyyy` of `date`.
pub fn label(date: Date) -> String {
    format!("{:02}-{:02}-{:04}", date.day(), date.month(), date.year())
}

/// Today's local date, `dd-mm-yyyy`.
pub fn today() -> String {
    label(jiff::ZonedDateTime::now().date())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_is_day_month_year_with_zero_padding() {
        assert_eq!(label(Date::constant(2026, 12, 2)), "02-12-2026");
        assert_eq!(label(Date::constant(2027, 1, 31)), "31-01-2027");
        assert_eq!(label(Date::constant(999, 3, 9)), "09-03-0999");
    }

    #[test]
    fn today_has_the_shape_of_a_date() {
        let text = today();
        let parts: Vec<_> = text.split('-').collect();
        assert_eq!(parts.len(), 3, "{text}");
        assert_eq!(
            parts.iter().map(|p| p.len()).collect::<Vec<_>>(),
            [2, 2, 4],
            "{text}"
        );
        assert!(parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit())));
    }
}
