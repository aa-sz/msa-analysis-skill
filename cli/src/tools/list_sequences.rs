use crate::core::error::CliError;
use crate::core::loader::LoadedMsa;
use crate::core::output::TextRenderable;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SequenceHeaderItem {
    pub seq: usize,
    pub header: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ListSequencesOutput {
    pub total_sequences: usize,
    pub start_seq: usize,
    pub limit: usize,
    pub returned_count: usize,
    pub remaining_count: usize,
    pub items: Vec<SequenceHeaderItem>,
}

impl TextRenderable for ListSequencesOutput {
    fn render_text(&self) -> String {
        let mut lines = vec!["seq\theader".to_string()];
        lines.extend(
            self.items
                .iter()
                .map(|item| format!("{}\t{}", item.seq, item.header)),
        );
        lines.join("\n")
    }
}

pub fn list_sequences(
    msa: &LoadedMsa,
    start: usize,
    limit: usize,
) -> Result<ListSequencesOutput, CliError> {
    if limit < 1 {
        return Err(CliError::InvalidArgument("limit must be >= 1".to_string()));
    }
    if start > msa.n_sequences {
        return Err(CliError::InvalidArgument(format!(
            "start out of range. Valid start <= {}",
            msa.n_sequences
        )));
    }
    let end = (start + limit).min(msa.n_sequences);
    let items = (start..end)
        .map(|idx| SequenceHeaderItem {
            seq: idx + 1,
            header: msa.headers[idx].clone(),
        })
        .collect::<Vec<_>>();

    Ok(ListSequencesOutput {
        total_sequences: msa.n_sequences,
        start_seq: if msa.n_sequences == 0 { 1 } else { start + 1 },
        limit,
        returned_count: items.len(),
        remaining_count: msa.n_sequences.saturating_sub(end),
        items,
    })
}
