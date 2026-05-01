use std::{fs::File, io::BufWriter, io::Write, path::PathBuf};
use log::debug;

use calamine::{Data, Range, Reader, open_workbook_auto};

pub struct CsvConverter {
    xslx_src: PathBuf,
    csv_target: PathBuf,

    sheet_name: String,
}

impl CsvConverter {
    pub fn new(from: String, sheet: String, to: String) -> Self {
        CsvConverter {
            xslx_src: PathBuf::from(from),
            csv_target: PathBuf::from(to),
            sheet_name: sheet,
        }
    }

    pub fn convert(&self) {
        // TODO: More check
        match self.xslx_src.extension().and_then(|s| s.to_str()) {
            Some("xlsx") | Some("xls") => (),
            _ => panic!("Not xslx file."),
        }

        let mut workbook = open_workbook_auto(&self.xslx_src).unwrap();
        let range = workbook.worksheet_range(&self.sheet_name).unwrap();

        let mut csv_file = BufWriter::new(File::create(&self.csv_target).unwrap());

        write_to_csv(&mut csv_file, &range).unwrap();
    }
}

// COPY FROM calamine EXAMPLES
// Write the Excel data as strings to a CSV file. Uses a semicolon (`;`) as the
// field separator.
//
// Note, this is a simplified version of CSV and doesn't handle quoting of
// separators or other special cases. See the `csv.rs` crate for a more robust
// solution.
fn write_to_csv<W: Write>(output_file: &mut W, range: &Range<Data>) -> std::io::Result<()> {
    let max_column = range.get_size().1 - 1;

    for rows in range.rows() {
        for (col_number, cell_data) in rows.iter().enumerate() {
            match cell_data {
                Data::Empty => Ok(()),
                Data::Int(i) => write!(output_file, "{i}"),
                Data::Bool(b) => write!(output_file, "{b}"),
                Data::Error(e) => write!(output_file, "{e:?}"),
                Data::Float(f) => write!(output_file, "{f}"),
                Data::DateTime(d) => {
                    debug!("get DateTime type in write_to_csv");
                    let (year, month, day, ..) = d.to_ymd_hms_milli();
                    write!(output_file, "{year}/{month}/{day}")
                }
                Data::String(s) | Data::DateTimeIso(s) | Data::DurationIso(s) => {
                    write!(output_file, "{s}")
                }
            }?;

            // Write the field separator except for the last column.
            if col_number != max_column {
                write!(output_file, ";")?;
            }
        }

        write!(output_file, "\r\n")?;
    }

    Ok(())
}
