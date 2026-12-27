// SPDX-License-Identifier: EUPL-1.2
//! Days, as the files of four-loops write them: `2026-12-22`.

pub use toml::value::Datetime as Day;

/// Today, in universal time.
pub fn today() -> Day {
    let date = time::OffsetDateTime::now_utc().date();
    Day {
        date: Some(toml::value::Date { year: date.year() as u16, month: date.month().into(), day: date.day() }),
        time: None,
        offset: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn today_is_written_as_a_day_alone() {
        let written = today().to_string();
        assert_eq!(written.len(), "2026-12-22".len(), "{written}");
        assert_eq!(written.parse::<Day>().unwrap(), today());
        assert!(written.as_str() > "2026-12-21", "the year first, then the month: {written}");
    }
}
