use wasm_bindgen::prelude::*;
use calamine::{Reader, Xlsx, Data};
use serde::Serialize;

#[derive(Serialize)]
pub struct SheetData {
    name: String,
    rows: Vec<Vec<String>>,
}

#[wasm_bindgen]
pub fn parse_excel(buf: &[u8]) -> JsValue {
    let mut sheets = Vec::new();
    let cursor = std::io::Cursor::new(buf);
    let mut workbook = Xlsx::new(cursor).unwrap();
    for sheet_name in workbook.sheet_names().to_owned() {
        if let Ok(range) = workbook.worksheet_range(&sheet_name) {
            let rows = range.rows().map(|row| {
                row.iter().map(|cell| match cell {
                    Data::Empty => "".to_string(),
                    _ => cell.to_string(),
                }).collect()
            }).collect();
            sheets.push(SheetData { name: sheet_name, rows });
        }
    }
    JsValue::from_serde(&sheets).unwrap()
}

