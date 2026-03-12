use crate::core::error::CliError;
use crate::tools::{
    ColumnDistributionOutput, ConsensusOutput, ListSequencesOutput, PrettyPrintRegionOutput,
    ReadColumnsOutput, ReadSequencesOutput, ResidueLengthBetweenCoordsOutput,
};
use serde::Serialize;

pub trait TextRenderable {
    fn render_text(&self) -> String;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Yaml,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RowRange {
    pub row_start: usize,
    pub row_end: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ColRange {
    pub col_start: usize,
    pub col_end: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResolvedBounds {
    pub row_start: usize,
    pub row_end: usize,
    pub col_start: usize,
    pub col_end: usize,
}

#[derive(Debug, Clone)]
pub enum CommandOutput {
    ListSequences(ListSequencesOutput),
    ReadSequences(ReadSequencesOutput),
    ReadColumns(ReadColumnsOutput),
    Consensus(ConsensusOutput),
    PrettyPrintRegion(PrettyPrintRegionOutput),
    ColumnDistribution(ColumnDistributionOutput),
    ResidueLengthBetweenCoords(ResidueLengthBetweenCoordsOutput),
}

impl CommandOutput {
    pub fn render(&self, format: OutputFormat) -> Result<String, CliError> {
        match format {
            OutputFormat::Text => Ok(self.render_text()),
            OutputFormat::Yaml => match self {
                Self::ListSequences(value) => to_yaml(value),
                Self::ReadSequences(value) => to_yaml(value),
                Self::ReadColumns(value) => to_yaml(value),
                Self::Consensus(value) => to_yaml(value),
                Self::PrettyPrintRegion(value) => to_yaml(value),
                Self::ColumnDistribution(value) => to_yaml(value),
                Self::ResidueLengthBetweenCoords(value) => to_yaml(value),
            },
        }
    }

    pub fn render_text(&self) -> String {
        match self {
            Self::ListSequences(value) => value.render_text(),
            Self::ReadSequences(value) => value.render_text(),
            Self::ReadColumns(value) => value.render_text(),
            Self::Consensus(value) => value.render_text(),
            Self::PrettyPrintRegion(value) => value.render_text(),
            Self::ColumnDistribution(value) => value.render_text(),
            Self::ResidueLengthBetweenCoords(value) => value.render_text(),
        }
    }
}

pub fn to_yaml<T: Serialize>(value: &T) -> Result<String, CliError> {
    let rendered =
        serde_yaml::to_string(value).map_err(|err| CliError::Internal(err.to_string()))?;
    Ok(rendered
        .strip_prefix("---\n")
        .unwrap_or(&rendered)
        .trim_end()
        .to_string())
}
