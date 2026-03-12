use crate::core::error::CliError;
use crate::core::loader::LoadedMsa;
use crate::core::output::{ResolvedBounds, TextRenderable};
use crate::core::utils::validate_window;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReadColumnRow {
    pub seq: usize,
    pub slice: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReadColumnsOutput {
    pub bounds: ResolvedBounds,
    pub n_rows: usize,
    pub n_cols: usize,
    pub rows: Vec<ReadColumnRow>,
}

impl TextRenderable for ReadColumnsOutput {
    fn render_text(&self) -> String {
        let mut lines = vec![format!(
            "rows {}-{}, cols {}-{} ({}x{})",
            self.bounds.row_start,
            self.bounds.row_end,
            self.bounds.col_start,
            self.bounds.col_end,
            self.n_rows,
            self.n_cols
        )];
        lines.extend(
            self.rows
                .iter()
                .map(|row| format!("{}\t{}", row.seq, row.slice)),
        );
        lines.join("\n")
    }
}

pub fn read_columns(
    msa: &LoadedMsa,
    row_start: usize,
    col_start: usize,
    row_end: Option<usize>,
    col_end: Option<usize>,
) -> Result<ReadColumnsOutput, CliError> {
    let (rs, re) = validate_window(row_start, row_end, msa.n_sequences, "row")?;
    let (cs, ce) = validate_window(col_start, col_end, msa.n_columns, "col")?;
    let rows = (rs..re)
        .map(|idx| ReadColumnRow {
            seq: idx + 1,
            slice: msa.seqs[idx][cs..ce].to_string(),
        })
        .collect::<Vec<_>>();

    Ok(ReadColumnsOutput {
        bounds: ResolvedBounds {
            row_start: rs + 1,
            row_end: re,
            col_start: cs + 1,
            col_end: ce,
        },
        n_rows: re - rs,
        n_cols: ce - cs,
        rows,
    })
}
