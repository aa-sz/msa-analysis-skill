---
name: Multiple Sequence Alignment analysis skill
description: Use this skill whenever you need to extract insights from a multiple sequence alignments. Provides structured output, quantitative analysis methods and paginated view of MSA optimized for LLMs.
---

# Multiple Sequence Alignment Analysis

Use this skill when the task is to inspect, summarize, compare, or quantify an aligned FASTA multiple sequence alignment. The bundled `msa-analysis-cli` executable is the engine behind the skill, but the skill should be treated as an MSA analysis workflow: choose the right view, extract only the needed window, and return compact outputs that are useful in an LLM context.

## What This Skill Is For

- paginated inspection of large MSAs without dumping the full file
- listing or sampling sequences before deeper analysis
- reading aligned windows across selected rows and columns
- computing consensus across a region
- measuring residue composition at one or many columns
- comparing subgroup behavior with row-restricted analyses
- estimating ungapped residue content within aligned coordinate windows

## Analysis Workflow

1. Start with the smallest useful window.
2. Choose the command by the biological or analytical question, not by file structure.
3. Prefer text output for human or LLM-facing summaries.
4. Use `--format yaml` only when a structured downstream consumer needs it.
5. If the requested region is broad, inspect a representative slice first and widen only if needed.

## Tool Mapping

- "Which sequences are present?" -> `list-sequences --seq START-END`
- "Show me the aligned residues in this region." -> `read-columns --row START-END --col START-END`
- "Show the full aligned sequence for selected entries." -> `read-sequences --seq START-END`
- "What is the dominant residue pattern across this window?" -> `consensus --col START-END`
- "Give me a readable alignment block." -> `pretty-print-region --row START-END --col START-END`
- "What residues occur at this position?" -> `column-distribution --col IDX`
- "How does residue composition change across a region?" -> `column-distribution --col START-END`
- "How many real residues does each sequence contribute in this aligned interval?" -> `residue-length-between-coords --seq START-END --col START-END`

## Output Rules

- Use `--seq`, `--row`, and `--col` with one-based ranges such as `5-12`.
- `column-distribution --col IDX` returns a ranked per-position summary.
- `column-distribution --col START-END` returns a TSV matrix with one row per position and one column per amino acid identity.
- Prefer short representative outputs in responses. Avoid pasting very long alignment blocks unless explicitly requested.
- For subgroup analysis, restrict rows first, then compute consensus or distributions on that subset.

## Implementation Detail

- Source project lives in `../../cli/`.
- Bundled binary lives in `scripts/msa-analysis-cli.exe` on Windows and `scripts/msa-analysis-cli` on Linux/macOS.
- In this repo, rebuild and sync from the project root with:
  - PowerShell: `.\build-and-sync.ps1`
  - Bash: `./build-and-sync.sh`
- When the skill is copied elsewhere, only the bundled binaries in `scripts/` are needed.
- If output appears inconsistent with source, rerun one of those scripts before trusting the binary.

## References

- Read `references/cli-usage.md` for command syntax, examples, and output shapes.
