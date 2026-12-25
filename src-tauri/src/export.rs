//! Writes a table to CSV or XLSX. Features only build the rows.

use std::path::Path;

use rust_xlsxwriter::{Format, Workbook};
use serde::Deserialize;
use specta::Type;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ExportFormat {
    Csv,
    Xlsx,
}

impl ExportFormat {
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Xlsx => "xlsx",
        }
    }
}

// ponytail: the whole table sits in memory; stream rows if exports reach hundreds of MB.
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Blocking: call it from `spawn_blocking`.
pub fn write(table: &Table, format: ExportFormat, path: &Path) -> AppResult<()> {
    let bytes = match format {
        ExportFormat::Csv => csv(table),
        ExportFormat::Xlsx => xlsx(table),
    }?;
    Ok(std::fs::write(path, bytes)?)
}

/// Spreadsheets run a cell that starts with one of these as a formula.
fn neutralise(cell: &str) -> String {
    if cell.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{cell}")
    } else {
        cell.to_owned()
    }
}

/// UTF-8 with BOM and CRLF, which is what Excel needs to open it correctly.
fn csv(table: &Table) -> AppResult<Vec<u8>> {
    let mut writer = csv::WriterBuilder::new()
        .terminator(csv::Terminator::CRLF)
        .from_writer("\u{feff}".as_bytes().to_vec());
    for row in std::iter::once(&table.headers).chain(&table.rows) {
        writer
            .write_record(row.iter().map(|c| neutralise(c)))
            .map_err(AppError::unexpected)?;
    }
    writer.into_inner().map_err(AppError::unexpected)
}

fn xlsx(table: &Table) -> AppResult<Vec<u8>> {
    let build = || {
        let mut book = Workbook::new();
        let sheet = book.add_worksheet();
        let bold = Format::new().set_bold();
        for (col, header) in (0u16..).zip(&table.headers) {
            sheet.write_string_with_format(0, col, header, &bold)?;
        }
        for (row, cells) in (1u32..).zip(&table.rows) {
            for (col, cell) in (0u16..).zip(cells) {
                // Always a text cell, so formulas in the data stay inert.
                sheet.write_string(row, col, cell)?;
            }
        }
        sheet.autofit();
        book.save_to_buffer()
    };
    build().map_err(AppError::unexpected)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Table {
        Table {
            headers: vec!["Judul".into(), "Isi".into()],
            rows: vec![vec!["=SUM(A1)".into(), "a,\"b\"\nc".into()]],
        }
    }

    #[test]
    fn csv_opens_in_excel_and_cannot_inject_formulas() {
        assert_eq!(
            String::from_utf8(csv(&table()).unwrap()).unwrap(),
            "\u{feff}Judul,Isi\r\n'=SUM(A1),\"a,\"\"b\"\"\nc\"\r\n"
        );
    }

    #[test]
    fn xlsx_is_written_to_disk() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.xlsx");
        write(&table(), ExportFormat::Xlsx, &path).unwrap();
        assert!(std::fs::read(path).unwrap().starts_with(b"PK"));
    }
}
