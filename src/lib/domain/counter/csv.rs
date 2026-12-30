//! The export shape: a `day,count` header and one ISO date row per entry.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::{CounterName, DayCount};

/// What a file is named after when its counter's name has no letters or digits.
const UNNAMED: &str = "counter";

/// Renders entries as CSV text, oldest first. Dates are `YYYY-MM-DD`, so the
/// file sorts correctly as plain text and needs no quoting.
pub fn render(entries: &[DayCount]) -> String {
    let mut sorted: Vec<&DayCount> = entries.iter().collect();
    sorted.sort_by_key(|e| e.day);
    let mut out = String::from("day,count\n");
    for e in sorted {
        // Writing to a String cannot fail.
        let _ = writeln!(out, "{},{}", e.day.format("%Y-%m-%d"), e.count);
    }
    out
}

/// One file name per counter name, in order and all different:
/// `count-push-ups.csv`, then `count-push-ups (2).csv` for the next name
/// with the same slug. A slug has no spaces, so a numbered name is never
/// another counter's own.
pub fn file_names<'a>(names: impl IntoIterator<Item = &'a CounterName>) -> Vec<String> {
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    names
        .into_iter()
        .map(|name| {
            let mut slug = name.slug();
            if slug.is_empty() {
                UNNAMED.clone_into(&mut slug);
            }
            let n = used.entry(slug.clone()).or_default();
            *n = n.saturating_add(1);
            if *n == 1 {
                format!("count-{slug}.csv")
            } else {
                format!("count-{slug} ({n}).csv")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    #[test]
    fn repeated_file_names_are_numbered() {
        let names = [
            "Push-ups",
            "Squats",
            "Push ups",
            "push/ups",
            "\u{1f4aa}",
            "Counter",
        ]
        .map(|n| CounterName::new(n).unwrap());
        assert_eq!(
            file_names(&names),
            [
                "count-push-ups.csv",
                "count-squats.csv",
                "count-push-ups (2).csv",
                "count-push-ups (3).csv",
                "count-counter.csv",
                "count-counter (2).csv",
            ]
        );
    }

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn header_only_when_empty() {
        assert_eq!(render(&[]), "day,count\n");
    }

    #[test]
    fn rows_sorted_oldest_first() {
        let entries = [
            DayCount {
                day: d(2026, 3, 2),
                count: 20,
            },
            DayCount {
                day: d(2026, 3, 1),
                count: 15,
            },
        ];
        assert_eq!(
            render(&entries),
            "day,count\n2026-03-01,15\n2026-03-02,20\n"
        );
    }
}
