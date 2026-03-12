use crate::core::error::{CliError, UnalignedOffender};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct LoadedMsa {
    pub abs_path: String,
    pub headers: Vec<String>,
    pub seqs: Vec<String>,
    pub n_sequences: usize,
    pub n_columns: usize,
    pub estimated_bytes: usize,
}

pub fn resolve_msa_path(msa_path: &str) -> Result<PathBuf, CliError> {
    let candidate = PathBuf::from(msa_path);
    let resolved = if candidate.is_absolute() {
        candidate
    } else {
        std::env::current_dir()
            .map_err(|err| CliError::Internal(err.to_string()))?
            .join(candidate)
    };
    let canonical = resolved.canonicalize().map_err(|_| {
        CliError::NotFound(format!("MSA path does not exist: {}", resolved.display()))
    })?;
    Ok(canonical)
}

pub fn load_msa(msa_path: &str) -> Result<LoadedMsa, CliError> {
    let abs_path = resolve_msa_path(msa_path)?;
    let contents =
        fs::read_to_string(&abs_path).map_err(|err| CliError::Internal(err.to_string()))?;
    let mut headers = Vec::new();
    let mut seqs = Vec::new();
    let mut current_header: Option<String> = None;
    let mut current_seq = String::new();

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('>') {
            if let Some(header) = current_header.take() {
                headers.push(header);
                seqs.push(current_seq.to_uppercase());
                current_seq.clear();
            }
            current_header = Some(rest.trim().to_string());
        } else {
            if current_header.is_none() {
                return Err(CliError::InvalidArgument(
                    "Empty MSA file: no FASTA records found.".to_string(),
                ));
            }
            current_seq.push_str(line);
        }
    }

    if let Some(header) = current_header.take() {
        headers.push(header);
        seqs.push(current_seq.to_uppercase());
    }

    if headers.is_empty() {
        return Err(CliError::InvalidArgument(
            "Empty MSA file: no FASTA records found.".to_string(),
        ));
    }

    let expected = seqs[0].len();
    let offenders: Vec<UnalignedOffender> = seqs
        .iter()
        .enumerate()
        .filter_map(|(idx, seq)| {
            if seq.len() == expected {
                None
            } else {
                Some(UnalignedOffender {
                    seq: idx + 1,
                    header: headers[idx].clone(),
                    observed_length: seq.len(),
                })
            }
        })
        .collect();

    if !offenders.is_empty() {
        return Err(CliError::UnalignedMsa {
            msa_path: abs_path.display().to_string(),
            expected_length: expected,
            offenders,
        });
    }

    let estimated_bytes = headers
        .iter()
        .zip(seqs.iter())
        .map(|(h, s)| h.len() + s.len())
        .sum::<usize>()
        + headers.len() * 64
        + seqs.len() * 64
        + 256;

    Ok(LoadedMsa {
        abs_path: abs_path.display().to_string(),
        n_sequences: seqs.len(),
        n_columns: expected,
        headers,
        seqs,
        estimated_bytes,
    })
}
