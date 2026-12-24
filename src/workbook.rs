use std::path::Path;

use anyhow::{Context, Result};
use calamine::{Data, Range, Reader, open_workbook_auto};

pub(crate) fn read_sheet(path: &Path, sheet_name: &str) -> Result<Range<Data>> {
    let mut workbook = open_workbook_auto(path)
        .with_context(|| format!("failed to open workbook '{}'", path.display()))?;
    workbook.worksheet_range(sheet_name).with_context(|| {
        format!(
            "failed to read worksheet '{sheet_name}' from '{}'",
            path.display()
        )
    })
}

pub(crate) fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::DateTime(datetime) => {
            let (year, month, day, ..) = datetime.to_ymd_hms_milli();
            format!("{year}/{month}/{day}")
        }
        _ => cell.to_string(),
    }
}
