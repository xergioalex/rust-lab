//! Reads a CSV file, describes its columns, and filters and sorts its rows.

use serde::Serialize;
use std::cmp::Ordering;

const SHOWN: usize = 12;

#[derive(Serialize)]
struct Column {
    name: String,
    /// "number" when every filled cell is one, "text" otherwise.
    kind: &'static str,
    empty: usize,
    min: Option<f64>,
    max: Option<f64>,
    mean: Option<f64>,
}

#[derive(Serialize)]
struct Report {
    rows: usize,
    matching: usize,
    columns: Vec<Column>,
    preview: Vec<Vec<String>>,
}

fn describe(name: &str, cells: impl Iterator<Item = impl AsRef<str>>) -> Column {
    let (mut empty, mut count, mut sum) = (0, 0u32, 0.0);
    let (mut min, mut max) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut numeric = true;
    for cell in cells {
        let cell = cell.as_ref().trim();
        if cell.is_empty() {
            empty += 1;
        } else if let Some(number) = cell.parse::<f64>().ok().filter(|n| n.is_finite()) {
            count += 1;
            sum += number;
            min = min.min(number);
            max = max.max(number);
        } else {
            numeric = false;
        }
    }
    let numeric = numeric && count > 0;
    Column {
        name: name.to_string(),
        kind: if numeric { "number" } else { "text" },
        empty,
        min: numeric.then_some(min),
        max: numeric.then_some(max),
        mean: numeric.then(|| sum / f64::from(count)),
    }
}

fn compare(a: &str, b: &str) -> Ordering {
    match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
        (Ok(a), Ok(b)) => a.total_cmp(&b),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        _ => a.cmp(b),
    }
}

/// The first line has the order and the filter, separated by a tab:
/// "-2\tana" sorts by the second column, from high to low, and keeps the rows
/// with "ana". The rest is the file.
pub fn explore(input: &str) -> String {
    let (question, file) = input.split_once('\n').unwrap_or((input, ""));
    let (order, filter) = question.split_once('\t').unwrap_or((question, ""));
    let order: i32 = order.parse().unwrap_or(0);

    match read(file, order, &filter.to_lowercase()) {
        Ok(report) => serde_json::to_string(&report).expect("a report is always valid JSON"),
        Err(error) => format!("error {error}"),
    }
}

fn read(file: &str, order: i32, filter: &str) -> Result<Report, csv::Error> {
    let mut reader = csv::Reader::from_reader(file.as_bytes());
    let headers = reader.headers()?.clone();
    let rows = reader.records().collect::<Result<Vec<_>, _>>()?;

    let columns = headers
        .iter()
        .enumerate()
        .map(|(i, name)| describe(name, rows.iter().map(|row| &row[i])))
        .collect();

    let mut chosen: Vec<_> = rows
        .iter()
        .filter(|row| filter.is_empty() || row.iter().any(|c| c.to_lowercase().contains(filter)))
        .collect();
    let column = order.unsigned_abs() as usize;
    if (1..=headers.len()).contains(&column) {
        chosen.sort_by(|a, b| {
            let (a, b) = if order < 0 { (b, a) } else { (a, b) };
            compare(&a[column - 1], &b[column - 1])
        });
    }
    Ok(Report {
        rows: rows.len(),
        matching: chosen.len(),
        columns,
        preview: chosen
            .into_iter()
            .take(SHOWN)
            .map(|row| row.iter().map(str::to_string).collect())
            .collect(),
    })
}

labkit::text_demo!(explore);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comma_inside_quotes_is_not_a_border() {
        let answer = explore("0\t\nname,city\nAna,\"Pereira, Risaralda\"");
        assert!(answer.contains(r#"["Ana","Pereira, Risaralda"]"#));
    }

    #[test]
    fn numbers_are_sorted_as_numbers() {
        let answer = explore("1\t\nn\n10\n9\n100");
        assert!(answer.contains(r#"[["9"],["10"],["100"]]"#));
    }

    #[test]
    fn a_short_row_is_an_error_with_a_place() {
        assert!(explore("0\t\na,b\n1").contains("line: 2"));
    }
}
