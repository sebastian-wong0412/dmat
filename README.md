# dmat

dmat shows how much time has passed since a past date or how much time is left until a future date.

## Usage

Run dmat from the project directory with Cargo.

```sh
cargo run -- 2026-12-31
cargo run -- 2026-12-31 in_day
```

Dates can use `YYYY-MM-DD`, `YYYY/MM/DD`, or `YYYYMMDD`. By default, dmat reports years, months, and days. Use `in_day`, `in_week`, or `in_hour` to get the difference in days, whole weeks, or hours.
