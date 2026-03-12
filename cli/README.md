# msa-analysis-cli

Rust CLI port of the `msa_analysis` MCP toolset.

## Commands

- `list-sequences`
- `read-sequences`
- `read-columns`
- `consensus`
- `pretty-print-region`
- `column-distribution`
- `residue-length-between-coords`

Each command prints JSON to stdout. Errors also print JSON and exit non-zero.

## Example

```powershell
cargo run -- read-columns ..\msa_analysis\tests\data\aligned.fasta --row-start 0 --row-end 2 --col-start 0 --col-end 4
```
