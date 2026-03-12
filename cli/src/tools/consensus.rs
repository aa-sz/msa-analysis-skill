use crate::core::error::CliError;
use crate::core::formatters::consensus_tsv;
use crate::core::loader::LoadedMsa;
use crate::core::output::{ColRange, RowRange, TextRenderable};
use crate::core::utils::{
    counts_all_for_column, counts_for_rows, resolve_row_window, round_to, validate_window,
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConsensusColumn {
    pub col: usize,
    pub consensus_char: Option<String>,
    pub consensus_pct: Option<f64>,
    pub denominator: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConsensusOutput {
    pub cols: ColRange,
    pub rows: RowRange,
    pub columns: Vec<ConsensusColumn>,
    pub table_3row_tsv: String,
}

impl TextRenderable for ConsensusOutput {
    fn render_text(&self) -> String {
        format!(
            "cols {}-{}  rows {}-{}\n{}",
            self.cols.col_start,
            self.cols.col_end,
            self.rows.row_start,
            self.rows.row_end,
            self.table_3row_tsv
        )
    }
}

pub fn consensus(
    msa: &LoadedMsa,
    col_start: usize,
    col_end: Option<usize>,
    include_gaps: bool,
    precision: usize,
    row_index: Option<usize>,
    row_count: Option<usize>,
) -> Result<ConsensusOutput, CliError> {
    let (cs, ce) = validate_window(col_start, col_end, msa.n_columns, "col")?;
    let (rs, re) = resolve_row_window(msa.n_sequences, row_index, row_count)?;
    let use_full_rows = rs == 0 && re == msa.n_sequences;

    let mut columns = Vec::new();
    let mut idxs_1 = Vec::new();
    let mut pcts = Vec::new();
    let mut aas = Vec::new();

    for col in cs..ce {
        let counts = if use_full_rows {
            let all = counts_all_for_column(&msa.seqs, col);
            if include_gaps {
                all
            } else {
                all.into_iter().filter(|(aa, _)| *aa != '-').collect()
            }
        } else {
            counts_for_rows(&msa.seqs, rs, re, col, include_gaps)
        };

        let (consensus_char, denominator, rounded) = if let Some((aa, count)) = counts
            .iter()
            .max_by(|left, right| left.1.cmp(right.1).then_with(|| right.0.cmp(left.0)))
        {
            let denominator = if include_gaps {
                re - rs
            } else {
                counts.values().sum()
            };
            let pct = if denominator == 0 {
                None
            } else {
                Some(round_to(
                    (*count as f64 / denominator as f64) * 100.0,
                    precision,
                ))
            };
            (Some(*aa), denominator, pct)
        } else {
            (None, 0, None)
        };

        columns.push(ConsensusColumn {
            col: col + 1,
            consensus_char: consensus_char.map(|aa| aa.to_string()),
            consensus_pct: rounded,
            denominator,
        });
        idxs_1.push(col + 1);
        pcts.push(rounded);
        aas.push(consensus_char);
    }

    Ok(ConsensusOutput {
        cols: ColRange {
            col_start: cs + 1,
            col_end: ce,
        },
        rows: RowRange {
            row_start: rs + 1,
            row_end: re,
        },
        columns,
        table_3row_tsv: consensus_tsv(&idxs_1, &pcts, &aas),
    })
}
