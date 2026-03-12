use crate::core::error::CliError;
use crate::core::formatters::table_tsv;
use crate::core::loader::LoadedMsa;
use crate::core::output::{ColRange, RowRange, TextRenderable};
use crate::core::utils::{counts_all_for_column, counts_for_rows, resolve_row_window, round_to};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ResidueDistributionItem {
    pub aa: String,
    pub count: usize,
    pub proportion: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SingleColumnDistributionOutput {
    pub col: usize,
    pub rows: RowRange,
    pub denominator: usize,
    pub cutoff_mode: String,
    pub residues: Vec<ResidueDistributionItem>,
    pub cumulative_returned_proportion: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct MultiColumnDistributionRow {
    pub col: usize,
    pub proportions: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct MultiColumnDistributionOutput {
    pub cols: ColRange,
    pub rows: RowRange,
    pub denominator: usize,
    pub aa_columns: Vec<String>,
    pub items: Vec<MultiColumnDistributionRow>,
    pub tsv: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum ColumnDistributionOutput {
    Single(SingleColumnDistributionOutput),
    Multi(MultiColumnDistributionOutput),
}

impl TextRenderable for ColumnDistributionOutput {
    fn render_text(&self) -> String {
        match self {
            Self::Single(value) => {
                let mut lines = vec![format!(
                    "column {}  rows {}-{}  n={}  cutoff={}",
                    value.col,
                    value.rows.row_start,
                    value.rows.row_end,
                    value.denominator,
                    value.cutoff_mode
                )];
                lines.extend(
                    value
                        .residues
                        .iter()
                        .map(|item| format!("{}\t{}\t{:.3}", item.aa, item.count, item.proportion)),
                );
                lines.join("\n")
            }
            Self::Multi(value) => value.tsv.clone(),
        }
    }
}

fn counts_for_column(
    msa: &LoadedMsa,
    col_index: usize,
    row_start: usize,
    row_end: usize,
) -> BTreeMap<char, usize> {
    if row_start == 0 && row_end == msa.n_sequences {
        counts_all_for_column(&msa.seqs, col_index)
    } else {
        counts_for_rows(&msa.seqs, row_start, row_end, col_index, true)
    }
}

fn single_column_distribution(
    msa: &LoadedMsa,
    col_index: usize,
    show_all: bool,
    precision: usize,
    row_index: Option<usize>,
    row_count: Option<usize>,
) -> Result<SingleColumnDistributionOutput, CliError> {
    if col_index >= msa.n_columns {
        return Err(CliError::InvalidArgument(format!(
            "col out of range. Valid range is [1, {}].",
            msa.n_columns
        )));
    }
    let (rs, re) = resolve_row_window(msa.n_sequences, row_index, row_count)?;
    let denominator = re - rs;
    let counts = counts_for_column(msa, col_index, rs, re);

    let mut ranked = counts.into_iter().collect::<Vec<_>>();
    ranked.sort_by(|left, right| {
        let left_prop = if denominator == 0 {
            0.0
        } else {
            left.1 as f64 / denominator as f64
        };
        let right_prop = if denominator == 0 {
            0.0
        } else {
            right.1 as f64 / denominator as f64
        };
        right_prop
            .partial_cmp(&left_prop)
            .unwrap()
            .then_with(|| left.0.cmp(&right.0))
    });

    let mut residues = Vec::new();
    let mut cumulative = 0.0;
    for (aa, count) in ranked {
        let proportion = if denominator == 0 {
            0.0
        } else {
            round_to(count as f64 / denominator as f64, precision)
        };
        residues.push(ResidueDistributionItem {
            aa: aa.to_string(),
            count,
            proportion,
        });
        cumulative += if denominator == 0 {
            0.0
        } else {
            count as f64 / denominator as f64
        };
        if !show_all && cumulative >= 0.95 {
            break;
        }
    }

    Ok(SingleColumnDistributionOutput {
        col: col_index + 1,
        rows: RowRange {
            row_start: rs + 1,
            row_end: re,
        },
        denominator,
        cutoff_mode: if show_all { "all" } else { "p95" }.to_string(),
        residues,
        cumulative_returned_proportion: round_to(cumulative, precision),
    })
}

pub fn column_distribution(
    msa: &LoadedMsa,
    col_start: usize,
    col_end: Option<usize>,
    show_all: bool,
    precision: usize,
    row_index: Option<usize>,
    row_count: Option<usize>,
) -> Result<ColumnDistributionOutput, CliError> {
    let end_exclusive = col_end.unwrap_or(col_start + 1);
    if col_start >= msa.n_columns || end_exclusive > msa.n_columns || end_exclusive <= col_start {
        return Err(CliError::InvalidArgument(format!(
            "col is invalid: valid range is 1-{}",
            msa.n_columns
        )));
    }
    if end_exclusive == col_start + 1 {
        return single_column_distribution(
            msa, col_start, show_all, precision, row_index, row_count,
        )
        .map(ColumnDistributionOutput::Single);
    }

    let (rs, re) = resolve_row_window(msa.n_sequences, row_index, row_count)?;
    let denominator = re - rs;
    let mut aa_set = BTreeSet::new();
    let mut raw_rows = Vec::new();

    for col in col_start..end_exclusive {
        let counts = counts_for_column(msa, col, rs, re);
        for aa in counts.keys() {
            aa_set.insert(aa.to_string());
        }
        raw_rows.push((col, counts));
    }

    let aa_columns = aa_set.into_iter().collect::<Vec<_>>();
    let items = raw_rows
        .into_iter()
        .map(|(col, counts)| {
            let proportions = aa_columns
                .iter()
                .map(|aa| {
                    let aa_char = aa.chars().next().unwrap_or_default();
                    let count = counts.get(&aa_char).copied().unwrap_or(0);
                    let proportion = if denominator == 0 {
                        0.0
                    } else {
                        round_to(count as f64 / denominator as f64, precision)
                    };
                    (aa.clone(), proportion)
                })
                .collect::<BTreeMap<_, _>>();
            MultiColumnDistributionRow {
                col: col + 1,
                proportions,
            }
        })
        .collect::<Vec<_>>();

    let mut header = vec!["col".to_string()];
    header.extend(aa_columns.iter().cloned());
    let body = items
        .iter()
        .map(|row| {
            let mut fields = vec![row.col.to_string()];
            fields.extend(aa_columns.iter().map(|aa| {
                format!(
                    "{:.*}",
                    precision,
                    row.proportions.get(aa).copied().unwrap_or_default()
                )
            }));
            fields
        })
        .collect::<Vec<_>>();

    Ok(ColumnDistributionOutput::Multi(
        MultiColumnDistributionOutput {
            cols: ColRange {
                col_start: col_start + 1,
                col_end: end_exclusive,
            },
            rows: RowRange {
                row_start: rs + 1,
                row_end: re,
            },
            denominator,
            aa_columns,
            items,
            tsv: table_tsv(&header, &body),
        },
    ))
}
