pub mod core;
pub mod tools;

pub use core::error::{CliError, ErrorPayload, UnalignedOffender};
pub use core::fixtures::fixture_path;
pub use core::loader::{load_msa, resolve_msa_path, LoadedMsa};
pub use core::output::{ColRange, CommandOutput, OutputFormat, ResolvedBounds, RowRange};
pub use core::ranges::{
    parse_one_based_index, parse_one_based_range, parse_one_based_span, OneBasedRange, OneBasedSpan,
};
pub use core::utils::validate_window;
pub use tools::{
    column_distribution, consensus, list_sequences, pretty_print_region, read_columns,
    read_sequences, residue_length_between_coords, ColumnDistributionOutput, ConsensusColumn,
    ConsensusOutput, ListSequencesOutput, MultiColumnDistributionOutput,
    MultiColumnDistributionRow, PrettyPrintRegionOutput, ReadColumnRow, ReadColumnsOutput,
    ReadSequenceItem, ReadSequencesOutput, ResidueDistributionItem,
    ResidueLengthBetweenCoordsOutput, ResidueLengthItem, SequenceHeaderItem,
    SingleColumnDistributionOutput,
};

#[cfg(test)]
mod tests;
