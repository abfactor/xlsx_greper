use std::path::Path;

use anyhow::Result;
use calamine::{Data, Range};
use log::info;

use crate::workbook::{cell_to_string, read_sheet};

pub fn find_rows(path: &Path, sheet_name: &str, pattern: &str) -> Result<Vec<Vec<String>>> {
    let range = read_sheet(path, sheet_name)?;
    Ok(matching_rows(&range, pattern))
}

fn matching_rows(range: &Range<Data>, pattern: &str) -> Vec<Vec<String>> {
    let mut matches = Vec::new();

    for (row_index, row) in range.rows().enumerate() {
        let cells = row.iter().map(cell_to_string).collect::<Vec<_>>();
        if cells.iter().any(|cell| cell.contains(pattern)) {
            info!("Found pattern at row {}", row_index + 1);
            matches.push(cells);
        }
    }

    matches
}

#[cfg(test)]
mod tests {
    use calamine::{Cell, Data, Range};

    use super::matching_rows;

    #[test]
    fn returns_each_matching_row_once_with_all_cells() {
        let range = Range::from_sparse(vec![
            Cell::new((0, 0), Data::String("match here".to_owned())),
            Cell::new((0, 1), Data::String("also match".to_owned())),
            Cell::new((1, 0), Data::String("no hit".to_owned())),
            Cell::new((2, 0), Data::String("another match".to_owned())),
        ]);

        assert_eq!(
            matching_rows(&range, "match"),
            vec![
                vec!["match here".to_owned(), "also match".to_owned()],
                vec!["another match".to_owned(), String::new()],
            ]
        );
    }
}
