use crate::core::error::CliError;
use std::collections::BTreeMap;

const RESET: &str = "\x1b[0m";

pub fn color_map() -> BTreeMap<char, &'static str> {
    BTreeMap::from([
        ('-', "\x1b[90m"),
        ('A', "\x1b[93m"),
        ('C', "\x1b[92m"),
        ('D', "\x1b[91m"),
        ('E', "\x1b[91m"),
        ('F', "\x1b[93m"),
        ('G', "\x1b[90m"),
        ('H', "\x1b[94m"),
        ('I', "\x1b[93m"),
        ('K', "\x1b[94m"),
        ('L', "\x1b[93m"),
        ('M', "\x1b[93m"),
        ('N', "\x1b[96m"),
        ('P', "\x1b[93m"),
        ('Q', "\x1b[96m"),
        ('R', "\x1b[94m"),
        ('S', "\x1b[96m"),
        ('T', "\x1b[96m"),
        ('V', "\x1b[93m"),
        ('W', "\x1b[93m"),
        ('Y', "\x1b[93m"),
    ])
}

pub fn label_block(header: &str, label_width: usize) -> Result<String, CliError> {
    if label_width < 1 {
        return Err(CliError::InvalidArgument(
            "label_width must be >= 1".to_string(),
        ));
    }
    let core = if header.len() > label_width {
        if label_width >= 3 {
            format!("{}...", &header[..label_width - 3])
        } else {
            header[..label_width].to_string()
        }
    } else {
        header.to_string()
    };
    let padded = if core.len() < label_width {
        format!("{core}{}", ".".repeat(label_width - core.len()))
    } else {
        core
    };
    Ok(format!("[{padded}]"))
}

pub fn colorize_sequence(seq: &str) -> String {
    let map = color_map();
    let mut out = String::new();
    for aa in seq.chars() {
        if let Some(color) = map.get(&aa) {
            out.push_str(color);
            out.push(aa);
            out.push_str(RESET);
        } else {
            out.push(aa);
        }
    }
    out
}

pub fn consensus_tsv(
    col_indices_1: &[usize],
    pcts: &[Option<f64>],
    aas: &[Option<char>],
) -> String {
    let idx_row = col_indices_1
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join("\t");
    let pct_row = pcts
        .iter()
        .map(|value| {
            value
                .map(|pct| format!("{pct:.1}"))
                .unwrap_or_else(|| "NA".to_string())
        })
        .collect::<Vec<_>>()
        .join("\t");
    let aa_row = aas
        .iter()
        .map(|value| {
            value
                .map(|aa| aa.to_string())
                .unwrap_or_else(|| "-".to_string())
        })
        .collect::<Vec<_>>()
        .join("\t");

    [
        "CONSENSUS_WINDOW".to_string(),
        "index_base: 1".to_string(),
        format!("indices:\t{idx_row}"),
        format!("consensus_pct:\t{pct_row}"),
        format!("consensus_aa:\t{aa_row}"),
    ]
    .join("\n")
}

pub fn table_tsv(header: &[String], rows: &[Vec<String>]) -> String {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(header.join("\t"));
    lines.extend(rows.iter().map(|row| row.join("\t")));
    lines.join("\n")
}
