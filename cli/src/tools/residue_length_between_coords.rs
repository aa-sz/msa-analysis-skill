use crate::core::error::CliError;
use crate::core::loader::LoadedMsa;
use crate::core::output::{ColRange, TextRenderable};
use crate::core::utils::validate_window;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResidueLengthItem {
    pub seq: usize,
    pub header: String,
    pub residue_length: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResidueLengthBetweenCoordsOutput {
    pub cols: ColRange,
    pub start_seq: usize,
    pub count: usize,
    pub returned_count: usize,
    pub items: Vec<ResidueLengthItem>,
}

impl TextRenderable for ResidueLengthBetweenCoordsOutput {
    fn render_text(&self) -> String {
        let mut lines = vec![format!(
            "cols {}-{}  sequences {}-{} (returned {})",
            self.cols.col_start,
            self.cols.col_end,
            self.start_seq,
            self.start_seq + self.returned_count.saturating_sub(1),
            self.returned_count
        )];
        lines.extend(
            self.items
                .iter()
                .map(|item| format!("{}\t{}\t{}", item.seq, item.residue_length, item.header)),
        );
        lines.join("\n")
    }
}

pub fn residue_length_between_coords(
    msa: &LoadedMsa,
    col_start: usize,
    col_end: usize,
    start: usize,
    count: usize,
) -> Result<ResidueLengthBetweenCoordsOutput, CliError> {
    if count < 1 {
        return Err(CliError::InvalidArgument("count must be >= 1".to_string()));
    }
    if start >= msa.n_sequences {
        return Err(CliError::InvalidArgument(format!(
            "start out of range. Valid start < {}",
            msa.n_sequences
        )));
    }
    let (cs, ce) = validate_window(col_start, Some(col_end), msa.n_columns, "col")?;
    let end = (start + count).min(msa.n_sequences);
    let items = (start..end)
        .map(|idx| {
            let residue_length = msa.seqs[idx][cs..ce]
                .chars()
                .filter(|aa| *aa != '-' && *aa != '.')
                .count();
            ResidueLengthItem {
                seq: idx + 1,
                header: msa.headers[idx].clone(),
                residue_length,
            }
        })
        .collect::<Vec<_>>();

    Ok(ResidueLengthBetweenCoordsOutput {
        cols: ColRange {
            col_start: cs + 1,
            col_end: ce,
        },
        start_seq: start + 1,
        count,
        returned_count: items.len(),
        items,
    })
}
