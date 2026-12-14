use serde_json::Value;
use std::iter;
use std::path::{Path, PathBuf};
use umya_spreadsheet::helper::coordinate::{column_index_from_string, string_from_column_index};
use umya_spreadsheet::{new_file_empty_worksheet, reader, writer, Cell, Workbook, Worksheet};

const MAX_COL: u32 = 16_384;
const MAX_ROW: u32 = 1_048_576;

type Coord = (u32, u32);
type Range = (Coord, Coord);

pub fn list_sheets(args: &Value) -> Result<String, String> {
    let wb = load(&path_arg(args)?)?;
    let lines: Vec<String> = wb
        .sheet_collection()
        .iter()
        .map(|sheet| {
            let used = used_range(sheet).map_or_else(|| "empty".to_string(), range_label);
            format!("{}  {used}", sheet.name())
        })
        .collect();
    Ok(lines.join("\n"))
}

pub fn preview(args: &Value) -> Result<String, String> {
    render(args, 100)
}

pub fn export_markdown(args: &Value) -> Result<String, String> {
    let mut output = path_arg(args)?.into_os_string();
    output.push(".md");
    let output = PathBuf::from(output);
    let table = render(args, 10_000)?;
    std::fs::write(&output, format!("{table}\n"))
        .map_err(|e| format!("Cannot write {}: {e}", output.display()))?;
    Ok(format!(
        "Wrote {}. Open it in Zed and run `markdown: open preview`.",
        output.display()
    ))
}

fn render(args: &Value, default_max_rows: u64) -> Result<String, String> {
    let wb = load(&path_arg(args)?)?;
    let sheet = sheet_arg(&wb, args)?;
    let ((c1, r1), (c2, r2)) = match str_arg(args, "range") {
        Some(text) => parse_range(text)?,
        None => used_range(sheet).unwrap_or(((1, 1), (1, 1))),
    };
    let max_rows = args
        .get("max_rows")
        .and_then(Value::as_u64)
        .unwrap_or(default_max_rows) as usize;
    let total = (r2 - r1 + 1) as usize;
    let shown = total.min(max_rows);

    let headers = iter::once(String::new()).chain((c1..=c2).map(string_from_column_index));
    let mut lines = vec![
        format!(
            "Sheet: {} ({})",
            sheet.name(),
            range_label(((c1, r1), (c2, r2)))
        ),
        String::new(),
        table_row(headers),
        format!("|{}", "---|".repeat((c2 - c1 + 2) as usize)),
    ];
    for row in r1..r1 + shown as u32 {
        let cells =
            iter::once(row.to_string()).chain((c1..=c2).map(|col| display(sheet, (col, row))));
        lines.push(table_row(cells));
    }
    if shown < total {
        lines.push(format!("... {} more rows omitted", total - shown));
    }
    Ok(lines.join("\n"))
}

pub fn write_cells(args: &Value) -> Result<String, String> {
    let path = path_arg(args)?;
    let cells = args
        .get("cells")
        .and_then(Value::as_object)
        .filter(|cells| !cells.is_empty())
        .ok_or("cells must be a non-empty object mapping A1 references to values")?;
    let edits = cells
        .iter()
        .map(|(reference, value)| Ok((parse_cell(reference)?, value)))
        .collect::<Result<Vec<_>, String>>()?;

    let mut wb = if path.exists() {
        load(&path)?
    } else {
        new_file_empty_worksheet()
    };
    let name = match str_arg(args, "sheet") {
        Some(name) => name.to_string(),
        None => wb
            .sheet_collection()
            .first()
            .map_or_else(|| "Sheet1".to_string(), |sheet| sheet.name().to_string()),
    };
    if wb.sheet_by_name(&name).is_err() {
        wb.new_sheet(&name).map_err(|e| e.to_string())?;
    }
    let sheet = wb.sheet_by_name_mut(&name).map_err(|e| e.to_string())?;
    for (coord, value) in &edits {
        set_value(sheet.cell_mut(*coord), value)?;
    }
    writer::xlsx::write(&wb, &path).map_err(|e| format!("Cannot save {}: {e}", path.display()))?;
    Ok(format!(
        "Wrote {} cells to {name} in {}",
        edits.len(),
        path.display()
    ))
}

fn set_value(cell: &mut Cell, value: &Value) -> Result<(), String> {
    match value {
        Value::Null => {
            cell.set_blank();
        }
        Value::Bool(flag) => {
            cell.set_value_bool(*flag);
        }
        Value::Number(number) => {
            cell.set_value_number(number.as_f64().ok_or("number out of range")?);
        }
        Value::String(text) => match text.strip_prefix('=') {
            Some(formula) => {
                cell.set_blank().set_formula(formula);
            }
            None => {
                cell.set_value_string(text);
            }
        },
        other => return Err(format!("Unsupported cell value: {other}")),
    }
    Ok(())
}

fn display(sheet: &Worksheet, coord: Coord) -> String {
    let Some(cell) = sheet.cell(coord) else {
        return String::new();
    };
    let value = cell.formatted_value();
    if !cell.is_formula() {
        return escape(&value);
    }
    let formula = escape(&format!("={}", cell.formula()));
    if value.is_empty() {
        formula
    } else {
        format!("{} ({formula})", escape(&value))
    }
}

fn escape(text: &str) -> String {
    text.replace('|', "\\|").replace(['\r', '\n'], " ")
}

fn table_row(cells: impl Iterator<Item = String>) -> String {
    format!("| {} |", cells.collect::<Vec<_>>().join(" | "))
}

fn used_range(sheet: &Worksheet) -> Option<Range> {
    let (col, row) = sheet.highest_column_and_row();
    (col > 0 && row > 0).then_some(((1, 1), (col, row)))
}

fn range_label(((c1, r1), (c2, r2)): Range) -> String {
    let start = format!("{}{r1}", string_from_column_index(c1));
    if (c1, r1) == (c2, r2) {
        return start;
    }
    format!("{start}:{}{r2}", string_from_column_index(c2))
}

fn parse_range(text: &str) -> Result<Range, String> {
    let (start, end) = text.split_once(':').unwrap_or((text, text));
    let (a, b) = (parse_cell(start)?, parse_cell(end)?);
    Ok(((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1))))
}

fn parse_cell(text: &str) -> Result<Coord, String> {
    let upper = text.trim().to_ascii_uppercase();
    let (letters, digits) = upper.split_at(
        upper
            .find(|c: char| c.is_ascii_digit())
            .unwrap_or(upper.len()),
    );
    let col_ok =
        (1..=3).contains(&letters.len()) && letters.bytes().all(|b| b.is_ascii_uppercase());
    let row = digits
        .parse::<u32>()
        .ok()
        .filter(|_| digits.bytes().all(|b| b.is_ascii_digit()));
    let col = col_ok.then(|| column_index_from_string(letters));
    match (col, row) {
        (Some(col), Some(row)) if (1..=MAX_COL).contains(&col) && (1..=MAX_ROW).contains(&row) => {
            Ok((col, row))
        }
        _ => Err(format!("Invalid cell reference: {text}")),
    }
}

fn path_arg(args: &Value) -> Result<PathBuf, String> {
    let path = PathBuf::from(str_arg(args, "path").ok_or("missing required argument: path")?);
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("xlsx") => Ok(path),
        _ => Err(format!(
            "Unsupported file type for {}: expected .xlsx",
            path.display()
        )),
    }
}

fn load(path: &Path) -> Result<Workbook, String> {
    if !path.is_file() {
        return Err(format!("File not found: {}", path.display()));
    }
    reader::xlsx::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))
}

fn sheet_arg<'a>(wb: &'a Workbook, args: &Value) -> Result<&'a Worksheet, String> {
    match str_arg(args, "sheet") {
        Some(name) => wb
            .sheet_by_name(name)
            .map_err(|_| format!("Sheet not found: {name}")),
        None => wb.sheet(0).map_err(|e| e.to_string()),
    }
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{SystemTime, UNIX_EPOCH};
    use umya_spreadsheet::new_file;

    fn temp_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("zed-excel-test-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parses_cell_refs_and_ranges() {
        assert_eq!(parse_cell("a1").unwrap(), (1, 1));
        assert_eq!(parse_cell("XFD1048576").unwrap(), (16_384, 1_048_576));
        for bad in ["A0", "XFE1", "1A", "A", "A1B", "$A$1", ""] {
            assert!(parse_cell(bad).is_err(), "{bad} should be rejected");
        }
        assert_eq!(parse_range("c3:a1").unwrap(), ((1, 1), (3, 3)));
        assert_eq!(parse_range("B2").unwrap(), ((2, 2), (2, 2)));
        assert!(parse_range("A1:").is_err());
    }

    #[test]
    fn rejects_unsupported_extension() {
        assert!(path_arg(&json!({"path": "book.csv"})).is_err());
        assert!(path_arg(&json!({"path": "BOOK.XLSX"})).is_ok());
        assert!(path_arg(&json!({})).is_err());
    }

    #[test]
    fn write_then_preview_round_trip() {
        let dir = temp_dir();
        let p = dir.join("book.xlsx");
        let p = p.to_str().unwrap();
        let written = write_cells(&json!({
            "path": p,
            "cells": {"A1": "Name", "B1": "Qty", "A2": "a|b", "B2": 3, "C2": "=B2*2", "D2": true, "A3": "x", "B3": null}
        }))
        .unwrap();
        assert_eq!(written, format!("Wrote 8 cells to Sheet1 in {p}"));

        let text = preview(&json!({"path": p})).unwrap();
        assert_eq!(
            text,
            [
                "Sheet: Sheet1 (A1:D3)",
                "",
                "|  | A | B | C | D |",
                "|---|---|---|---|---|",
                "| 1 | Name | Qty |  |  |",
                "| 2 | a\\|b | 3 | =B2*2 | TRUE |",
                "| 3 | x |  |  |  |",
            ]
            .join("\n")
        );

        let truncated = preview(&json!({"path": p, "max_rows": 1})).unwrap();
        assert!(truncated.ends_with("... 2 more rows omitted"));
        assert_eq!(list_sheets(&json!({"path": p})).unwrap(), "Sheet1  A1:D3");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn exports_markdown_next_to_workbook() {
        let dir = temp_dir();
        let p = dir.join("book.xlsx");
        let p = p.to_str().unwrap();
        write_cells(&json!({"path": p, "cells": {"A1": "x", "A150": 1}})).unwrap();
        let message = export_markdown(&json!({"path": p})).unwrap();
        let output = dir.join("book.xlsx.md");
        assert!(message.contains(output.to_str().unwrap()), "{message}");
        let text = std::fs::read_to_string(&output).unwrap();
        assert_eq!(
            text,
            format!("{}\n", render(&json!({"path": p}), 10_000).unwrap())
        );
        assert!(text.contains("| 150 | 1 |"));
        assert!(
            export_markdown(&json!({"path": dir.join("none.xlsx").to_str().unwrap()})).is_err()
        );
        assert!(!dir.join("none.xlsx.md").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn preview_shows_cached_formula_value() {
        let dir = temp_dir();
        let p = dir.join("formula.xlsx");
        let mut wb = new_file();
        let sheet = wb.sheet_by_name_mut("Sheet1").unwrap();
        sheet.cell_mut("A1").set_value_number(2.0);
        sheet
            .cell_mut("B1")
            .set_formula("A1*3")
            .set_formula_result_number(6.0);
        writer::xlsx::write(&wb, &p).unwrap();
        let text = preview(&json!({"path": p.to_str().unwrap(), "range": "A1:B1"})).unwrap();
        assert!(text.ends_with("| 1 | 2 | 6 (=A1*3) |"), "{text}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn writes_new_sheet_and_reports_errors() {
        let dir = temp_dir();
        let p = dir.join("book.xlsx");
        let p = p.to_str().unwrap();
        write_cells(&json!({"path": p, "cells": {"A1": 1}})).unwrap();
        write_cells(&json!({"path": p, "sheet": "Data", "cells": {"A1": "x"}})).unwrap();
        let sheets = list_sheets(&json!({"path": p})).unwrap();
        assert!(sheets.contains("Sheet1  A1"), "{sheets}");
        assert!(sheets.contains("Data  A1"), "{sheets}");
        assert!(preview(&json!({"path": p, "sheet": "Missing"})).is_err());
        assert!(preview(&json!({"path": "/nonexistent/none.xlsx"})).is_err());

        let bad_ref = dir.join("bad.xlsx");
        let bad_ref = bad_ref.to_str().unwrap();
        assert!(write_cells(&json!({"path": bad_ref, "cells": {"A0": 1}})).is_err());
        assert!(!Path::new(bad_ref).exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
