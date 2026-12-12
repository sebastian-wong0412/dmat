use chrono::ParseError;
use std::error::Error;
use std::fmt::{self, Formatter};

#[derive(Debug)]
pub enum DateParseError {
    InvalidFormat { input: String },
    Chrono(ParseError),
}

impl fmt::Display for DateParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            DateParseError::InvalidFormat { input } => write!(
                f,
                "invalid date '{input}': expected yyyyMMdd, yyyy-MM-dd or yyyy/MM/dd"
            ),
            DateParseError::Chrono(e) => write!(f, "date parse failed: {e}",),
        }
    }
}

impl Error for DateParseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            DateParseError::Chrono(e) => Some(e),
            _ => None,
        }
    }
}

impl From<chrono::ParseError> for DateParseError {
    fn from(e: chrono::ParseError) -> Self {
        DateParseError::Chrono(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn invalid_format_displays_the_original_input_and_has_no_source() {
        let error = DateParseError::InvalidFormat {
            input: " 24/2/29 ".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "invalid date ' 24/2/29 ': expected yyyyMMdd, yyyy-MM-dd or yyyy/MM/dd"
        );
        assert!(error.source().is_none());
    }

    #[test]
    fn conversion_preserves_the_chrono_error_in_the_message_and_source() {
        let cause = NaiveDate::parse_from_str("2023-02-29", "%Y-%m-%d").unwrap_err();
        let error = DateParseError::from(cause);

        assert!(matches!(error, DateParseError::Chrono(inner) if inner == cause));
        assert_eq!(error.to_string(), format!("date parse failed: {cause}"));
        assert_eq!(
            error.source().unwrap().downcast_ref::<ParseError>(),
            Some(&cause)
        );
    }
}
