use crate::core::error::CliError;
use crate::core::formatters::{color_map, colorize_sequence, label_block};
use crate::core::loader::LoadedMsa;
use crate::core::output::{ResolvedBounds, TextRenderable};
use crate::core::utils::validate_window;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PrettyPrintRegionOutput {
    pub bounds: ResolvedBounds,
    pub label_width: usize,
    pub plain_lines: Vec<String>,
    pub ansi_lines: Vec<String>,
    pub legend: BTreeMap<String, &'static str>,
}

impl TextRenderable for PrettyPrintRegionOutput {
    fn render_text(&self) -> String {
        self.plain_lines.join("\n")
    }
}

pub fn pretty_print_region(
    msa: &LoadedMsa,
    row_start: usize,
    col_start: usize,
    row_end: Option<usize>,
    col_end: Option<usize>,
    label_width: usize,
) -> Result<PrettyPrintRegionOutput, CliError> {
    let (rs, re) = validate_window(row_start, row_end, msa.n_sequences, "row")?;
    let (cs, ce) = validate_window(col_start, col_end, msa.n_columns, "col")?;

    let mut plain_lines = Vec::new();
    let mut ansi_lines = Vec::new();

    for idx in rs..re {
        let label = label_block(&msa.headers[idx], label_width)?;
        let seq_slice = &msa.seqs[idx][cs..ce];
        plain_lines.push(format!("{label}: {seq_slice}"));
        ansi_lines.push(format!("{label}: {}", colorize_sequence(seq_slice)));
    }

    let legend = color_map()
        .into_iter()
        .map(|(aa, color)| (aa.to_string(), color))
        .collect::<BTreeMap<_, _>>();

    Ok(PrettyPrintRegionOutput {
        bounds: ResolvedBounds {
            row_start: rs + 1,
            row_end: re,
            col_start: cs + 1,
            col_end: ce,
        },
        label_width,
        plain_lines,
        ansi_lines,
        legend,
    })
}
