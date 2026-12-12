use chrono::{Local, NaiveDate};
use dmat::{CalendarPeriod, calendar_period, parse_date};
use std::env;
use std::error::Error;
use std::process;

pub(crate) fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("{err}");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

struct Config {
    target_date: String,
    unit: Unit,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, String> {
        if args.len() < 2 {
            return Err(
                "Not enough arguments. Usage: dmat <date> [in_day|in_week|in_hour]".to_owned(),
            );
        } else if args.len() > 3 {
            return Err(
                "Too many arguments. Usage: dmat <date> [in_day|in_week|in_hour]".to_owned(),
            );
        }
        let target_date = args[1].clone();

        let unit = match args.get(2) {
            None => Unit::Mix,
            Some(raw) => Unit::parse(raw)?,
        };
        Ok(Config { target_date, unit })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    Day,
    Week,
    Hour,
    Mix,
}

impl Unit {
    fn parse(raw: &str) -> Result<Unit, String> {
        match raw {
            "in_day" => Ok(Unit::Day),
            "in_week" => Ok(Unit::Week),
            "in_hour" => Ok(Unit::Hour),
            other => Err(format!(
                "Invalid unit: {}, Try in_day, in_week or in_hour!",
                other
            )),
        }
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let target_date = parse_date(&config.target_date)?;
    let today = Local::now().date_naive();
    let delta = today - target_date;

    if delta.is_zero() {
        println!("Today is {today}! Present is precious.");
        return Ok(());
    }

    let past = delta.num_days() > 0;

    match config.unit {
        Unit::Mix => {
            let period = calendar_period(today, target_date).period;
            let phrase = format_period(period);
            if past {
                println!("There have been {phrase} since {target_date}!");
            } else {
                println!("There will be {phrase} until {target_date}!");
            }
        }
        Unit::Day => render_single(past, delta.num_days(), "day", target_date),
        Unit::Week => render_single(past, delta.num_weeks(), "week", target_date),
        Unit::Hour => render_single(past, delta.num_hours(), "hour", target_date),
    }
    Ok(())
}

fn render_single(past: bool, amount: i64, unit: &str, date: NaiveDate) {
    let amount = amount.unsigned_abs();
    let word = plural(amount as u32, unit);
    if past {
        println!("There have been {amount} {word} since {date}!");
    } else {
        println!("There will be {amount} {word} to {date} from now!");
    }
}

fn plural(n: u32, word: &str) -> String {
    if n == 1 {
        word.to_owned()
    } else {
        format!("{word}s")
    }
}

fn format_period(p: CalendarPeriod) -> String {
    let mut parts: Vec<String> = Vec::new();
    if p.years > 0 {
        parts.push(format!("{} {}", p.years, plural(p.years, "year")));
    }
    if p.months > 0 {
        parts.push(format!("{} {}", p.months, plural(p.months, "month")));
    }
    if p.days > 0 {
        parts.push(format!("{} {}", p.days, plural(p.days, "day")));
    }
    join_human(&parts)
}

fn join_human(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [only] => only.clone(),
        [one, two] => format!("{one} and {two}"),
        [all_but_last @ .., last] => format!("{} and {last}", all_but_last.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Days, Months, TimeDelta};
    use std::process::{Command, Output};

    #[test]
    fn unit_parse_all_valid() {
        assert_eq!(Ok(Unit::Day), Unit::parse("in_day"));
        assert_eq!(Ok(Unit::Week), Unit::parse("in_week"));
        assert_eq!(Ok(Unit::Hour), Unit::parse("in_hour"));
    }

    #[test]
    fn format_period_omits_zero_parts_and_joins_the_rest_in_order() {
        for (years, months, days, expected) in [
            (0, 0, 0, ""),
            (1, 0, 0, "1 year"),
            (0, 2, 0, "2 months"),
            (0, 0, 1, "1 day"),
            (2, 1, 0, "2 years and 1 month"),
            (1, 0, 2, "1 year and 2 days"),
            (0, 1, 2, "1 month and 2 days"),
            (2, 3, 4, "2 years, 3 months and 4 days"),
        ] {
            let period = CalendarPeriod {
                years,
                months,
                days,
            };
            assert_eq!(format_period(period), expected, "{period:?}");
        }
    }

    // Cargo builds the current binary even when the tests run from a clean checkout.
    fn run_cli(args: &[&str]) -> Output {
        Command::new(env!("CARGO"))
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(["run", "--quiet", "--frozen", "--bin", "dmat", "--"])
            .args(args)
            .output()
            .expect("failed to launch dmat through Cargo")
    }

    fn assert_cli_output(
        unit: Option<&str>,
        target: impl Fn(NaiveDate) -> NaiveDate,
        expected: &str,
    ) {
        // If the local date changes during the subprocess, repeat with the new date.
        for _ in 0..2 {
            let today = Local::now().date_naive();
            let date = target(today).to_string();
            let mut args = vec![date.as_str()];
            args.extend(unit);
            let output = run_cli(&args);
            assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
            assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
            if Local::now().date_naive() == today {
                let message = expected.replace("{date}", &date);
                assert_eq!(
                    String::from_utf8(output.stdout).unwrap(),
                    format!("{message}\n"),
                    "{args:?}"
                );
                return;
            }
        }
        panic!("local date changed during both CLI invocations");
    }

    #[test]
    fn today_has_the_same_message_for_every_unit() {
        for unit in [None, Some("in_day"), Some("in_week"), Some("in_hour")] {
            assert_cli_output(unit, |today| today, "Today is {date}! Present is precious.");
        }
    }

    #[test]
    fn omitted_unit_prints_a_calendar_period_for_past_and_future_dates() {
        assert_cli_output(
            None,
            |today| today - Days::new(1),
            "There have been 1 day since {date}!",
        );
        assert_cli_output(
            None,
            |today| today + Months::new(1) + Days::new(2),
            "There will be 1 month and 2 days until {date}!",
        );
    }

    #[test]
    fn single_units_print_absolute_amounts_with_the_correct_direction() {
        for (unit, offset, expected) in [
            ("in_day", -2, "There have been 2 days since {date}!"),
            ("in_day", 1, "There will be 1 day to {date} from now!"),
            ("in_hour", -1, "There have been 24 hours since {date}!"),
            ("in_hour", 2, "There will be 48 hours to {date} from now!"),
            ("in_week", -15, "There have been 2 weeks since {date}!"),
            ("in_week", 8, "There will be 1 week to {date} from now!"),
            ("in_week", -6, "There have been 0 weeks since {date}!"),
            ("in_week", 6, "There will be 0 weeks to {date} from now!"),
        ] {
            assert_cli_output(
                Some(unit),
                |today| today + TimeDelta::days(offset),
                expected,
            );
        }
    }

    #[test]
    fn invalid_invocations_exit_with_status_one_and_report_the_cause_on_stderr() {
        let cases: &[(&[&str], &str)] = &[
            (&[], "Not enough arguments. Usage: dmat <date>"),
            (
                &["20240229", "in_day", "extra"],
                "Too many arguments. Usage: dmat <date>",
            ),
            (&["20240229", "in_year"], "Invalid unit: in_year,"),
            (&["bad"], "Application error: invalid date 'bad':"),
            (
                &["20230229", "in_week"],
                "Application error: date parse failed:",
            ),
        ];
        for &(args, expected) in cases {
            let output = run_cli(args);
            assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
            assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert!(stderr.starts_with(expected), "{args:?}: {stderr:?}");
        }
    }
}
