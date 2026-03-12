use crate::core::error::CliError;
use std::collections::BTreeMap;

pub fn validate_window(
    start: usize,
    end: Option<usize>,
    size: usize,
    label: &str,
) -> Result<(usize, usize), CliError> {
    let resolved_end = end.unwrap_or(size);
    if resolved_end <= start {
        return Err(CliError::InvalidArgument(format!(
            "{label}_end must be > {label}_start"
        )));
    }
    if resolved_end > size {
        return Err(CliError::InvalidArgument(format!(
            "{label}_end out of range. Valid end <= {size}"
        )));
    }
    Ok((start, resolved_end))
}

pub fn resolve_row_window(
    n_sequences: usize,
    row_index: Option<usize>,
    row_count: Option<usize>,
) -> Result<(usize, usize), CliError> {
    if matches!(row_count, Some(0)) {
        return Err(CliError::InvalidArgument(
            "row_count must be >= 1".to_string(),
        ));
    }
    if row_index.is_none() && row_count.is_none() {
        return Ok((0, n_sequences));
    }

    let start = row_index.unwrap_or(0);
    if start >= n_sequences {
        return Err(CliError::InvalidArgument(format!(
            "row_index out of range. Valid row_index < {n_sequences}"
        )));
    }
    let end = row_count
        .map(|count| (start + count).min(n_sequences))
        .unwrap_or(n_sequences);
    if end <= start {
        return Err(CliError::InvalidArgument(
            "resolved row range is empty".to_string(),
        ));
    }
    Ok((start, end))
}

pub fn round_to(value: f64, precision: usize) -> f64 {
    let scale = 10_f64.powi(precision as i32);
    (value * scale).round() / scale
}

pub fn counts_for_rows(
    seqs: &[String],
    row_start: usize,
    row_end: usize,
    col_index: usize,
    include_gaps: bool,
) -> BTreeMap<char, usize> {
    let mut counts = BTreeMap::new();
    for seq in &seqs[row_start..row_end] {
        let aa = seq.as_bytes()[col_index] as char;
        if !include_gaps && aa == '-' {
            continue;
        }
        *counts.entry(aa).or_insert(0) += 1;
    }
    counts
}

pub fn counts_all_for_column(seqs: &[String], col_index: usize) -> BTreeMap<char, usize> {
    let mut counts = BTreeMap::new();
    for seq in seqs {
        let aa = seq.as_bytes()[col_index] as char;
        *counts.entry(aa).or_insert(0) += 1;
    }
    counts
}
