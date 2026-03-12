use clap::{Args, Parser, Subcommand, ValueEnum};
use msa_analysis_cli::{
    column_distribution, consensus, list_sequences, load_msa, parse_one_based_range,
    parse_one_based_span, pretty_print_region, read_columns, read_sequences,
    residue_length_between_coords, CliError, CommandOutput, LoadedMsa, OneBasedRange, OneBasedSpan,
    OutputFormat,
};

#[derive(Parser)]
#[command(name = "msa-analysis-cli")]
#[command(about = "Rust CLI for aligned FASTA MSA inspection")]
struct Cli {
    #[arg(long, global = true, value_enum, default_value_t = CliOutputFormat::Text)]
    format: CliOutputFormat,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum CliOutputFormat {
    Text,
    Yaml,
}

#[derive(Subcommand)]
enum Commands {
    ListSequences(ListSequencesArgs),
    ReadSequences(ReadSequencesArgs),
    ReadColumns(ReadColumnsArgs),
    Consensus(ConsensusArgs),
    PrettyPrintRegion(PrettyPrintRegionArgs),
    ColumnDistribution(ColumnDistributionArgs),
    ResidueLengthBetweenCoords(ResidueLengthBetweenCoordsArgs),
}

#[derive(Args)]
struct ListSequencesArgs {
    msa_path: String,
    #[arg(long)]
    seq: String,
}

#[derive(Args)]
struct ReadSequencesArgs {
    msa_path: String,
    #[arg(long)]
    seq: String,
}

#[derive(Args)]
struct ReadColumnsArgs {
    msa_path: String,
    #[arg(long)]
    row: String,
    #[arg(long)]
    col: String,
}

#[derive(Args)]
struct ConsensusArgs {
    msa_path: String,
    #[arg(long)]
    col: String,
    #[arg(long, default_value_t = false)]
    include_gaps: bool,
    #[arg(long, default_value_t = 1)]
    precision: usize,
    #[arg(long)]
    row: Option<String>,
}

#[derive(Args)]
struct PrettyPrintRegionArgs {
    msa_path: String,
    #[arg(long)]
    row: String,
    #[arg(long)]
    col: String,
    #[arg(long, default_value_t = 10)]
    label_width: usize,
}

#[derive(Args)]
struct ColumnDistributionArgs {
    msa_path: String,
    #[arg(long)]
    col: String,
    #[arg(long, default_value_t = false)]
    show_all: bool,
    #[arg(long, default_value_t = 3)]
    precision: usize,
    #[arg(long)]
    row: Option<String>,
}

#[derive(Args)]
struct ResidueLengthBetweenCoordsArgs {
    msa_path: String,
    #[arg(long)]
    col: String,
    #[arg(long)]
    seq: String,
}

fn main() {
    let cli = Cli::parse();
    let result = load_msa(cli.command.msa_path()).and_then(|msa| cli.command.run(&msa));
    emit(cli.format.into(), result);
}

impl Commands {
    fn msa_path(&self) -> &str {
        match self {
            Commands::ListSequences(args) => &args.msa_path,
            Commands::ReadSequences(args) => &args.msa_path,
            Commands::ReadColumns(args) => &args.msa_path,
            Commands::Consensus(args) => &args.msa_path,
            Commands::PrettyPrintRegion(args) => &args.msa_path,
            Commands::ColumnDistribution(args) => &args.msa_path,
            Commands::ResidueLengthBetweenCoords(args) => &args.msa_path,
        }
    }

    fn run(&self, msa: &LoadedMsa) -> Result<CommandOutput, CliError> {
        match self {
            Commands::ListSequences(args) => {
                let seqs = parse_one_based_range(&args.seq, "seq")?;
                list_sequences(msa, seqs.start_0, seq_len(seqs)).map(CommandOutput::ListSequences)
            }
            Commands::ReadSequences(args) => {
                let seqs = parse_one_based_range(&args.seq, "seq")?;
                read_sequences(msa, seqs.start_0, seq_len(seqs)).map(CommandOutput::ReadSequences)
            }
            Commands::ReadColumns(args) => {
                let rows = parse_one_based_range(&args.row, "row")?;
                let cols = parse_one_based_range(&args.col, "col")?;
                read_columns(
                    msa,
                    rows.start_0,
                    cols.start_0,
                    Some(rows.end_exclusive),
                    Some(cols.end_exclusive),
                )
                .map(CommandOutput::ReadColumns)
            }
            Commands::Consensus(args) => {
                let cols = parse_one_based_range(&args.col, "col")?;
                let rows = parse_optional_range(args.row.as_deref(), "row")?;
                consensus(
                    msa,
                    cols.start_0,
                    Some(cols.end_exclusive),
                    args.include_gaps,
                    args.precision,
                    rows.map(|range| range.start_0),
                    rows.map(seq_len),
                )
                .map(CommandOutput::Consensus)
            }
            Commands::PrettyPrintRegion(args) => {
                let rows = parse_one_based_range(&args.row, "row")?;
                let cols = parse_one_based_range(&args.col, "col")?;
                pretty_print_region(
                    msa,
                    rows.start_0,
                    cols.start_0,
                    Some(rows.end_exclusive),
                    Some(cols.end_exclusive),
                    args.label_width,
                )
                .map(CommandOutput::PrettyPrintRegion)
            }
            Commands::ColumnDistribution(args) => {
                let cols = parse_span(&args.col, "col")?;
                let rows = parse_optional_range(args.row.as_deref(), "row")?;
                column_distribution(
                    msa,
                    cols.start_0,
                    Some(cols.end_exclusive),
                    args.show_all,
                    args.precision,
                    rows.map(|range| range.start_0),
                    rows.map(seq_len),
                )
                .map(CommandOutput::ColumnDistribution)
            }
            Commands::ResidueLengthBetweenCoords(args) => {
                let cols = parse_one_based_range(&args.col, "col")?;
                let seqs = parse_one_based_range(&args.seq, "seq")?;
                residue_length_between_coords(
                    msa,
                    cols.start_0,
                    cols.end_exclusive,
                    seqs.start_0,
                    seq_len(seqs),
                )
                .map(CommandOutput::ResidueLengthBetweenCoords)
            }
        }
    }
}

impl From<CliOutputFormat> for OutputFormat {
    fn from(value: CliOutputFormat) -> Self {
        match value {
            CliOutputFormat::Text => OutputFormat::Text,
            CliOutputFormat::Yaml => OutputFormat::Yaml,
        }
    }
}

fn parse_optional_range(
    value: Option<&str>,
    label: &str,
) -> Result<Option<OneBasedRange>, CliError> {
    value
        .map(|text| parse_one_based_range(text, label))
        .transpose()
}

fn parse_span(value: &str, label: &str) -> Result<OneBasedRange, CliError> {
    match parse_one_based_span(value, label)? {
        OneBasedSpan::Index(index) => Ok(OneBasedRange {
            start_0: index,
            end_exclusive: index + 1,
        }),
        OneBasedSpan::Range(range) => Ok(range),
    }
}

fn seq_len(range: OneBasedRange) -> usize {
    range.end_exclusive - range.start_0
}

fn emit(format: OutputFormat, result: Result<CommandOutput, CliError>) {
    match result {
        Ok(value) => match value.render(format) {
            Ok(rendered) => println!("{rendered}"),
            Err(err) => {
                eprintln!("{}", err.render_text());
                std::process::exit(1);
            }
        },
        Err(err) => match err.render(format) {
            Ok(rendered) => {
                eprintln!("{rendered}");
                std::process::exit(1);
            }
            Err(fallback_err) => {
                eprintln!("{}", fallback_err.render_text());
                std::process::exit(1);
            }
        },
    }
}
