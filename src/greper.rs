use calamine::{self, DataType, Reader, open_workbook_auto};
use log::{debug, info};
use std::path::PathBuf;

pub struct Greper {
    target_file: String,
    sheet: String,
    pattern: String,
    result: Vec<usize>
}

impl Greper {
    pub fn new(target_file: String, sheet: String, pattern: String) -> Self {
        Self {
            target_file,
            sheet,
            pattern,
            result: Vec::new()
        }
    }

    pub fn act(mut self) {
        info!(
            "grep: {} from sheet: {} in  file: {}",
            self.pattern, self.sheet, self.target_file
        );
        // TODO: check target path.
        let workbook = open_workbook_auto(PathBuf::from(self.target_file));
        let range = workbook.unwrap().worksheet_range(&self.sheet).unwrap();

        // let max_columns = range.get_size().1 - 1;
        let mut row_num = 0;

        for rows in range.rows() {
            for (col_num, data) in rows.iter().enumerate() {
                let target_str;

                if data.is_datetime() {
                    let date_time = data.get_datetime().unwrap_or_default();
                    let (year, month, day, ..) = date_time.to_ymd_hms_milli();
                    target_str = format!("{year}/{month}/{day}");
                } else {
                    target_str = data.to_string();
                }

                if target_str.contains(&self.pattern) {
                    info!("Find pattern in row: {} column {}", row_num, col_num);
                    self.result.push(row_num);
                    break;
                }
            }
            row_num += 1;
        }

        // display
        for idx in self.result.iter() {
            let mut rows = range.rows();
            let col = rows.nth(*idx).unwrap();
            for cell_data in col.iter() {
                // TODO: better display
                match *cell_data {
                    calamine::Data::DateTime(ref date) => {
                        debug!("is DateTime type");
                        let (year, month, day, ..) = date.to_ymd_hms_milli();
                        println!("{year}/{month}/{day}");
                    }
                    calamine::Data::Empty => { info!("Empty cell"); }
                    calamine::Data::String(ref d) => {
                        let cell_string = d.trim();
                        if cell_string.contains(&self.pattern)&& d.len() <= 2 * self.pattern.len() {
                            println!("{d}");
                        } else {
                            println!("{d}");
                        }
                    }
                    _ => {
                        debug!("cell content: {:?}", cell_data.as_string().unwrap().as_bytes() );
                    }
                }
            }
            println!("");
        }
    }
}
