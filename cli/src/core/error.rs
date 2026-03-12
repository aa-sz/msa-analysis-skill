use crate::core::output::{to_yaml, OutputFormat};
use serde::Serialize;

#[derive(Debug)]
pub enum CliError {
    NotFound(String),
    InvalidArgument(String),
    UnalignedMsa {
        msa_path: String,
        expected_length: usize,
        offenders: Vec<UnalignedOffender>,
    },
    Internal(String),
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UnalignedOffender {
    pub seq: usize,
    pub header: String,
    pub observed_length: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UnalignedMsaDetails {
    pub msa_path: String,
    pub expected_length: usize,
    pub offenders: Vec<UnalignedOffender>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ErrorPayload {
    pub error_code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<UnalignedMsaDetails>,
}

impl CliError {
    pub fn to_payload(&self) -> ErrorPayload {
        match self {
            Self::NotFound(message) => ErrorPayload {
                error_code: "MSA_NOT_FOUND",
                message: message.clone(),
                details: None,
            },
            Self::InvalidArgument(message) => ErrorPayload {
                error_code: "INVALID_ARGUMENT",
                message: message.clone(),
                details: None,
            },
            Self::UnalignedMsa {
                msa_path,
                expected_length,
                offenders,
            } => ErrorPayload {
                error_code: "UNALIGNED_MSA",
                message: "Input is not a valid aligned MSA: all sequences must have equal length."
                    .to_string(),
                details: Some(UnalignedMsaDetails {
                    msa_path: msa_path.clone(),
                    expected_length: *expected_length,
                    offenders: offenders.clone(),
                }),
            },
            Self::Internal(message) => ErrorPayload {
                error_code: "INTERNAL_ERROR",
                message: message.clone(),
                details: None,
            },
        }
    }

    pub fn render(&self, format: OutputFormat) -> Result<String, CliError> {
        match format {
            OutputFormat::Text => Ok(self.render_text()),
            OutputFormat::Yaml => to_yaml(&self.to_payload()),
        }
    }

    pub fn render_text(&self) -> String {
        match self {
            Self::NotFound(message) | Self::InvalidArgument(message) | Self::Internal(message) => {
                message.clone()
            }
            Self::UnalignedMsa {
                msa_path,
                expected_length,
                offenders,
            } => {
                let mut lines = vec![
                    "Input is not a valid aligned MSA: all sequences must have equal length."
                        .to_string(),
                    format!("msa: {msa_path}"),
                    format!("expected_length: {expected_length}"),
                ];
                lines.extend(offenders.iter().map(|offender| {
                    format!(
                        "seq {}  {}  observed_length {}",
                        offender.seq, offender.header, offender.observed_length
                    )
                }));
                lines.join("\n")
            }
        }
    }
}
