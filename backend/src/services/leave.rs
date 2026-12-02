use chrono::{Datelike, NaiveDate, Weekday};

/// Count business days (Monday - Friday) inclusive between start_date and end_date.
/// If `is_half_day` is true and start_date == end_date, returns 0.5.
pub fn calculate_leave_days(start_date: NaiveDate, end_date: NaiveDate, is_half_day: bool) -> f64 {
    if end_date < start_date {
        return 0.0;
    }
    if is_half_day && start_date == end_date {
        return 0.5;
    }

    let mut current = start_date;
    let mut business_days = 0.0;
    while current <= end_date {
        if !matches!(current.weekday(), Weekday::Sat | Weekday::Sun) {
            business_days += 1.0;
        }
        if let Some(next) = current.succ_opt() {
            current = next;
        } else {
            break;
        }
    }

    // Fallback: if user picked weekend-only dates, count calendar days
    if business_days == 0.0 {
        ((end_date - start_date).num_days() + 1) as f64
    } else {
        business_days
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_half_day_leave() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        assert_eq!(calculate_leave_days(d, d, true), 0.5);
    }

    #[test]
    fn test_weekdays_excluding_weekend() {
        // 2026-12-04 (Fri) to 2026-12-07 (Mon) -> 2 business days (Fri, Mon)
        let start = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        assert_eq!(calculate_leave_days(start, end, false), 2.0);
    }
}
