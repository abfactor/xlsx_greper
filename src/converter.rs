use std::{fs::File, io::BufWriter, path::Path};

use anyhow::{Context, Result};
use calamine::{Data, Range};
use csv::WriterBuilder;

use crate::workbook::{cell_to_string, read_sheet};

pub fn convert(source: &Path, sheet_name: &str, target: &Path) -> Result<()> {
    let range = read_sheet(source, sheet_name)?;
    let file = File::create(target)
        .with_context(|| format!("failed to create output file '{}'", target.display()))?;
    let mut writer = WriterBuilder::new()
        .delimiter(b';')
        .terminator(csv::Terminator::CRLF)
        .from_writer(BufWriter::new(file));

    write_to_csv(&mut writer, &range)
        .with_context(|| format!("failed to write CSV file '{}'", target.display()))?;
    writer
        .flush()
        .with_context(|| format!("failed to flush CSV file '{}'", target.display()))?;

    Ok(())
}

fn write_to_csv<W: std::io::Write>(
    writer: &mut csv::Writer<W>,
    range: &Range<Data>,
) -> csv::Result<()> {
    for row in range.rows() {
        writer.write_record(row.iter().map(cell_to_string))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use calamine::{Cell, Data, Range};
    use csv::WriterBuilder;

    use super::write_to_csv;

    #[test]
    fn writes_semicolon_csv_with_escaped_cells() {
        let range = Range::from_sparse(vec![
            Cell::new((0, 0), Data::String("A;B".to_owned())),
            Cell::new((0, 1), Data::String("line 1\nline 2".to_owned())),
            Cell::new((0, 2), Data::Int(42)),
        ]);
        let mut writer = WriterBuilder::new()
            .delimiter(b';')
            .terminator(csv::Terminator::CRLF)
            .from_writer(Vec::new());

        write_to_csv(&mut writer, &range).expect("CSV serialization should succeed");
        let csv = writer
            .into_inner()
            .expect("CSV writer should flush successfully");

        assert_eq!(csv, b"\"A;B\";\"line 1\nline 2\";42\r\n");
    }
}
