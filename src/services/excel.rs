use std::io::Cursor;

use calamine::{Data, Reader, open_workbook_auto_from_rs};

/// Membaca baris data pada sheet pertama file Excel (melewati baris header index 0).
pub fn read_sheet_rows(bytes: &[u8]) -> laravel::Result<Vec<Vec<String>>> {
    let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes))
        .map_err(|err| laravel::Error::msg(format!("File Excel tidak dapat dibaca: {err}")))?;

    let Some(first_sheet) = workbook.sheet_names().first().cloned() else {
        return Ok(Vec::new());
    };

    let range = workbook
        .worksheet_range(&first_sheet)
        .map_err(|err| laravel::Error::msg(format!("Sheet Excel tidak valid: {err}")))?;

    let mut rows = Vec::new();
    for row in range.rows().skip(1) {
        let cells: Vec<String> = row.iter().map(cell_to_string).collect();
        if cells.iter().any(|cell| !cell.is_empty()) {
            rows.push(cells);
        }
    }

    Ok(rows)
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(text) => text.trim().to_owned(),
        Data::Int(value) => value.to_string(),
        Data::Float(value) => {
            if value.fract() == 0.0 && *value >= i64::MIN as f64 && *value <= i64::MAX as f64 {
                (*value as i64).to_string()
            } else {
                value.to_string()
            }
        }
        Data::Bool(flag) => {
            if *flag {
                "1".to_owned()
            } else {
                "0".to_owned()
            }
        }
        other => other.to_string().trim().to_owned(),
    }
}
