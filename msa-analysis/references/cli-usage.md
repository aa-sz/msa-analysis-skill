# msa-analysis-cli reference

This reference describes how the skill executes MSA analysis through the bundled CLI.

## Binary

- Bundled executable on Windows: `scripts/msa-analysis-cli.exe`
- Bundled executable on Linux/macOS: `scripts/msa-analysis-cli`
- Source project: `../../cli/`
- In this repo, sync scripts live at the project root:
  - PowerShell: `build-and-sync.ps1`
  - Bash: `build-and-sync.sh`

## Core invocation pattern

```powershell
.\scripts\msa-analysis-cli.exe <command> <msa_path> [flags]
```

```bash
./scripts/msa-analysis-cli <command> <msa_path> [flags]
```

## Flag conventions

- `--seq START-END`: one-based inclusive sequence window
- `--row START-END`: one-based inclusive row window
- `--col START-END`: one-based inclusive column window
- `--col IDX`: single position for `column-distribution`
- `--format yaml`: structured output instead of compact text

## Command examples

```powershell
.\scripts\msa-analysis-cli.exe list-sequences msa_analysis\euka_proka_curated.fasta --seq 1-5
.\scripts\msa-analysis-cli.exe read-sequences msa_analysis\euka_proka_curated.fasta --seq 10-12
.\scripts\msa-analysis-cli.exe read-columns msa_analysis\euka_proka_curated.fasta --row 1-3 --col 50-80
.\scripts\msa-analysis-cli.exe consensus msa_analysis\euka_proka_curated.fasta --col 100-120
.\scripts\msa-analysis-cli.exe pretty-print-region msa_analysis\euka_proka_curated.fasta --row 1-4 --col 100-120
.\scripts\msa-analysis-cli.exe column-distribution msa_analysis\euka_proka_curated.fasta --col 57
.\scripts\msa-analysis-cli.exe column-distribution msa_analysis\euka_proka_curated.fasta --col 57-65
.\scripts\msa-analysis-cli.exe residue-length-between-coords msa_analysis\euka_proka_curated.fasta --seq 1-5 --col 100-250
```

## Output expectations

- `list-sequences`: TSV with `seq` and `header`
- `read-sequences`: TSV with `seq`, `header`, `aligned_sequence`
- `read-columns`: summary line plus `seq<TAB>slice`
- `consensus`: summary plus 3-row TSV-like block
- `pretty-print-region`: aligned display block with truncated labels
- `column-distribution --col IDX`: summary plus ranked residue rows `aa<TAB>count<TAB>proportion`
- `column-distribution --col START-END`: TSV matrix headed by `col`
- `residue-length-between-coords`: summary plus `seq<TAB>residue_length<TAB>header`

## Selection guidance

- Use `read-columns` when the user wants alignment slices across multiple sequences.
- Use `pretty-print-region` when readability matters more than TSV.
- Use `consensus` when the user wants dominant residues across a window.
- Use `column-distribution` for per-position composition, especially subgroup comparisons with `--row`.
- Use `residue-length-between-coords` when the user cares about ungapped sequence content in an aligned window.

## LLM-oriented usage

- Prefer the narrowest window that answers the question.
- For exploratory work, start with `list-sequences`, then inspect a small region with `read-columns` or `pretty-print-region`.
- For quantitative follow-up, move to `consensus` or `column-distribution`.
- For structured downstream processing, use `--format yaml`; otherwise keep the default compact text.
