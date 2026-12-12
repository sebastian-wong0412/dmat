use crate::error::DateParseError;
use chrono::NaiveDate;

pub fn parse_date(raw_date: &str) -> Result<NaiveDate, DateParseError> {
    let digits: String = raw_date.chars().filter(|c| c.is_ascii_digit()).collect();

    if digits.len() != 8 {
        Err(DateParseError::InvalidFormat {
            input: raw_date.to_owned(),
        })
    } else {
        NaiveDate::parse_from_str(&digits, "%Y%m%d").map_err(DateParseError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_parse_valid() {
        let target = NaiveDate::parse_from_str("1999-09-10", "%Y-%m-%d").unwrap();
        assert_eq!(target, parse_date("19990910").unwrap());
        assert_eq!(target, parse_date("1999-09-10").unwrap());
        assert_eq!(target, parse_date("1999/09/10").unwrap());
    }

    #[test]
    fn ignores_non_ascii_digits_and_separators_when_eight_ascii_digits_remain() {
        let expected = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        for input in [" 2024/02-29 ", "2024年02月29日", "v２:2024.02.29"] {
            assert_eq!(parse_date(input).unwrap(), expected, "{input:?}");
        }
    }

    #[test]
    fn accepts_four_digit_year_boundaries_and_gregorian_leap_days() {
        for (input, year, month, day) in [
            ("00000101", 0, 1, 1),
            ("0001-01-01", 1, 1, 1),
            ("2000/02/29", 2000, 2, 29),
            ("99991231", 9999, 12, 31),
        ] {
            assert_eq!(
                parse_date(input).unwrap(),
                NaiveDate::from_ymd_opt(year, month, day).unwrap(),
                "{input}"
            );
        }
    }

    #[test]
    fn wrong_ascii_digit_count_returns_the_original_input() {
        for raw in [
            "",
            " /- ",
            " 2024-2-29 ",
            "2024/02/290",
            "２０２４０２２９",
            "2024-02-2９",
        ] {
            let error = parse_date(raw).unwrap_err();
            assert!(
                matches!(&error, DateParseError::InvalidFormat { input } if input == raw),
                "{raw:?} returned {error:?}"
            );
        }
    }

    #[test]
    fn invalid_calendar_dates_return_a_chrono_error() {
        for input in [
            "2024-00-01",
            "2024-13-01",
            "2024-01-00",
            "2024-01-32",
            "2024-04-31",
            "2023-02-29",
            "1900-02-29",
        ] {
            assert!(
                matches!(parse_date(input), Err(DateParseError::Chrono(_))),
                "{input}"
            );
        }
    }
}
