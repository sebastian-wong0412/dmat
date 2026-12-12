use chrono::{Months, NaiveDate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarPeriod {
    pub years: u32,
    pub months: u32,
    pub days: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateDiff {
    pub period: CalendarPeriod,
    pub direction: Direction,
}

pub fn calendar_period(a: NaiveDate, b: NaiveDate) -> DateDiff {
    let (start, end, direction) = if a <= b {
        (a, b, Direction::Forward)
    } else {
        (b, a, Direction::Backward)
    };

    let mut cursor = start;

    let mut years = 0u32;
    while let Some(next) = cursor.checked_add_months(Months::new(12)) {
        if next > end {
            break;
        }
        cursor = next;
        years += 1;
    }

    let mut months = 0u32;
    while let Some(next) = cursor.checked_add_months(Months::new(1)) {
        if next > end {
            break;
        }
        cursor = next;
        months += 1;
    }

    let days = u32::try_from((end - cursor).num_days()).unwrap();
    DateDiff {
        period: CalendarPeriod {
            years,
            months,
            days,
        },
        direction,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn full_span() {
        let diff = calendar_period(ymd(1999, 9, 10), ymd(2026, 12, 10));
        assert_eq!(diff.direction, Direction::Forward);
        assert_eq!(
            diff.period,
            CalendarPeriod {
                years: 27,
                months: 3,
                days: 0
            }
        )
    }

    fn assert_span(start: NaiveDate, end: NaiveDate, years: u32, months: u32, days: u32) {
        let period = CalendarPeriod {
            years,
            months,
            days,
        };
        for (a, b, direction) in [
            (start, end, Direction::Forward),
            (end, start, Direction::Backward),
        ] {
            assert_eq!(
                calendar_period(a, b),
                DateDiff { period, direction },
                "{a} to {b}"
            );
        }
    }

    #[test]
    fn equal_dates_have_a_zero_forward_period() {
        for date in [NaiveDate::MIN, ymd(2024, 2, 29), NaiveDate::MAX] {
            let diff = calendar_period(date, date);
            assert_eq!(diff.direction, Direction::Forward);
            assert_eq!(
                diff.period,
                CalendarPeriod {
                    years: 0,
                    months: 0,
                    days: 0
                }
            );
        }
    }

    #[test]
    fn counts_only_completed_months_and_years() {
        assert_span(ymd(2023, 12, 31), ymd(2024, 1, 1), 0, 0, 1);
        assert_span(ymd(2024, 5, 15), ymd(2024, 6, 14), 0, 0, 30);
        assert_span(ymd(2024, 5, 15), ymd(2024, 6, 15), 0, 1, 0);
        assert_span(ymd(2021, 5, 15), ymd(2022, 5, 14), 0, 11, 29);
        assert_span(ymd(2021, 5, 15), ymd(2022, 5, 15), 1, 0, 0);
        assert_span(ymd(2021, 5, 15), ymd(2023, 7, 18), 2, 2, 3);
    }

    #[test]
    fn monthly_steps_continue_from_the_clamped_day() {
        assert_span(ymd(2023, 1, 31), ymd(2023, 2, 27), 0, 0, 27);
        assert_span(ymd(2023, 1, 31), ymd(2023, 2, 28), 0, 1, 0);
        assert_span(ymd(2023, 1, 31), ymd(2023, 3, 31), 0, 2, 3);
        assert_span(ymd(2024, 1, 31), ymd(2024, 3, 31), 0, 2, 2);
        assert_span(ymd(2023, 1, 31), ymd(2024, 1, 30), 0, 12, 2);
    }

    #[test]
    fn leap_days_affect_elapsed_days_and_yearly_anniversaries() {
        assert_span(ymd(1900, 2, 28), ymd(1900, 3, 1), 0, 0, 1);
        assert_span(ymd(2000, 2, 28), ymd(2000, 3, 1), 0, 0, 2);
        assert_span(ymd(2020, 2, 29), ymd(2021, 2, 28), 1, 0, 0);
        assert_span(ymd(2020, 2, 29), ymd(2024, 2, 29), 4, 0, 1);
    }

    #[test]
    fn handles_the_full_representable_date_range() {
        use chrono::Datelike;

        let min = NaiveDate::MIN;
        let max = NaiveDate::MAX;
        assert_span(min, min.succ_opt().unwrap(), 0, 0, 1);
        assert_span(max.pred_opt().unwrap(), max, 0, 0, 1);
        assert_span(min, max, (max.year() - min.year()) as u32, 11, 30);
    }
}
