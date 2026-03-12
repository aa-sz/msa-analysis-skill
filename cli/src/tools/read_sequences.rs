use crate::core::error::CliError;
use crate::core::loader::LoadedMsa;
use crate::core::output::TextRenderable;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReadSequenceItem {
    pub seq: usize,
    pub header: String,
    pub aligned_sequence: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReadSequencesOutput {
    pub start_seq: usize,
    pub count: usize,
    pub returned_count: usize,
    pub items: Vec<ReadSequenceItem>,
}

impl TextRenderable for ReadSequencesOutput {
    fn render_text(&self) -> String {
        let mut lines = vec!["seq\theader\taligned_sequence".to_string()];
        lines.extend(
            self.items
                .iter()
                .map(|item| format!("{}\t{}\t{}", item.seq, item.header, item.aligned_sequence)),
        );
        lines.join("\n")
    }
}

pub fn read_sequences(
    msa: &LoadedMsa,
    start: usize,
    count: usize,
) -> Result<ReadSequencesOutput, CliError> {
    if count < 1 {
        return Err(CliError::InvalidArgument("count must be >= 1".to_string()));
    }
    if start >= msa.n_sequences {
        return Err(CliError::InvalidArgument(format!(
            "start out of range. Valid start < {}",
            msa.n_sequences
        )));
    }
    let end = (start + count).min(msa.n_sequences);
    let items = (start..end)
        .map(|idx| ReadSequenceItem {
            seq: idx + 1,
            header: msa.headers[idx].clone(),
            aligned_sequence: msa.seqs[idx].clone(),
        })
        .collect::<Vec<_>>();

    Ok(ReadSequencesOutput {
        start_seq: start + 1,
        count,
        returned_count: items.len(),
        items,
    })
}
