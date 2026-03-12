use crate::core::error::CliError;
use crate::core::fixtures::fixture_path;
use crate::core::formatters::consensus_tsv;
use crate::core::loader::load_msa;
use crate::core::output::{to_yaml, RowRange, TextRenderable};
use crate::tools::{
    column_distribution, consensus, list_sequences, pretty_print_region, read_columns,
    read_sequences, residue_length_between_coords, ColumnDistributionOutput,
    ResidueDistributionItem,
};
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn load_aligned_msa() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    assert!(Path::new(&msa.abs_path).is_absolute());
    assert_eq!(msa.n_sequences, 3);
    assert_eq!(msa.n_columns, 8);
    assert_eq!(msa.headers[0], "alpha enzyme");
}

#[test]
fn load_unaligned_msa_structured_error_payload() {
    let err = load_msa(&fixture_path("unaligned.fasta")).unwrap_err();
    let payload = err.to_payload();
    assert_eq!(payload.error_code, "UNALIGNED_MSA");
    let details = payload.details.unwrap();
    assert_eq!(details.expected_length, 4);
    assert_eq!(details.offenders[0].seq, 2);
}

#[test]
fn load_unaligned_msa_text_error_is_compact() {
    let err = load_msa(&fixture_path("unaligned.fasta")).unwrap_err();
    let rendered = err.render_text();
    assert!(rendered.contains("expected_length: 4"));
    assert!(rendered.contains("seq 2"));
}

#[test]
fn list_sequences_and_read_sequences_use_typed_outputs() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = list_sequences(&msa, 0, 2).unwrap();
    assert_eq!(out.returned_count, 2);
    assert_eq!(out.items[0].seq, 1);
    assert_eq!(out.render_text(), "seq\theader\n1\talpha enzyme\n2\tbeta");

    let seqs = read_sequences(&msa, 1, 1).unwrap();
    assert_eq!(seqs.items[0].seq, 2);
    assert_eq!(seqs.items[0].aligned_sequence, "A-DTEF..");
    assert_eq!(
        seqs.render_text(),
        "seq\theader\taligned_sequence\n2\tbeta\tA-DTEF.."
    );
}

#[test]
fn read_columns_range() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = read_columns(&msa, 0, 0, Some(2), Some(4)).unwrap();
    assert_eq!(
        out.bounds,
        crate::ResolvedBounds {
            row_start: 1,
            row_end: 2,
            col_start: 1,
            col_end: 4,
        }
    );
    assert_eq!(out.rows[0].slice, "ACD-");
    assert_eq!(
        out.render_text(),
        "rows 1-2, cols 1-4 (2x4)\n1\tACD-\n2\tA-DT"
    );
}

#[test]
fn consensus_outputs_tsv() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = consensus(&msa, 0, Some(3), false, 1, None, None).unwrap();
    assert_eq!(out.cols.col_start, 1);
    assert_eq!(out.cols.col_end, 3);
    assert_eq!(out.rows.row_start, 1);
    assert_eq!(out.rows.row_end, 3);
    assert!(out.table_3row_tsv.contains("CONSENSUS_WINDOW"));
    assert!(out.table_3row_tsv.contains("index_base: 1"));
    assert!(out.render_text().starts_with("cols 1-3  rows 1-3"));
}

#[test]
fn pretty_print_region_aligns_labels() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = pretty_print_region(&msa, 0, 0, Some(3), Some(4), 10).unwrap();
    let brackets = out
        .plain_lines
        .iter()
        .map(|line| line.split(':').next().unwrap().to_string())
        .collect::<Vec<_>>();
    let lengths = brackets
        .iter()
        .map(|part| part.len())
        .collect::<BTreeSet<_>>();
    assert_eq!(lengths.len(), 1);
    assert!(brackets[0].starts_with('['));
    assert!(brackets[0].ends_with(']'));
}

#[test]
fn column_distribution_p95_includes_gap_when_needed() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = column_distribution(&msa, 1, Some(2), false, 3, None, None).unwrap();
    match out {
        ColumnDistributionOutput::Single(out) => {
            let aas = out
                .residues
                .iter()
                .map(|item| item.aa.as_str())
                .collect::<Vec<_>>();
            assert_eq!(aas, vec!["C", "-"]);
            assert_eq!(out.cutoff_mode, "p95");
            assert_eq!(
                out.rows,
                RowRange {
                    row_start: 1,
                    row_end: 3,
                }
            );
        }
        ColumnDistributionOutput::Multi(_) => panic!("expected single-column output"),
    }
}

#[test]
fn column_distribution_for_subgroup_rows() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = column_distribution(&msa, 1, Some(2), true, 3, Some(1), Some(2)).unwrap();
    match out {
        ColumnDistributionOutput::Single(out) => {
            assert_eq!(
                out.rows,
                RowRange {
                    row_start: 2,
                    row_end: 3,
                }
            );
            assert_eq!(out.denominator, 2);
            assert_eq!(
                out.residues,
                vec![
                    ResidueDistributionItem {
                        aa: "-".to_string(),
                        count: 1,
                        proportion: 0.5,
                    },
                    ResidueDistributionItem {
                        aa: "C".to_string(),
                        count: 1,
                        proportion: 0.5,
                    }
                ]
            );
        }
        ColumnDistributionOutput::Multi(_) => panic!("expected single-column output"),
    }
}

#[test]
fn column_distribution_range_renders_matrix_tsv() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = column_distribution(&msa, 0, Some(3), false, 3, None, None).unwrap();
    match out {
        ColumnDistributionOutput::Single(_) => panic!("expected multi-column output"),
        ColumnDistributionOutput::Multi(out) => {
            assert_eq!(out.cols.col_start, 1);
            assert_eq!(out.cols.col_end, 3);
            assert_eq!(
                out.aa_columns,
                vec![
                    "-".to_string(),
                    "A".to_string(),
                    "C".to_string(),
                    "D".to_string()
                ]
            );
            assert!(out.tsv.starts_with("col\t-\tA\tC\tD"));
            assert!(out.tsv.contains("1\t0.000\t1.000\t0.000\t0.000"));
        }
    }
}

#[test]
fn consensus_for_subgroup_rows() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = consensus(&msa, 1, Some(2), true, 1, Some(1), Some(2)).unwrap();
    assert_eq!(
        out.rows,
        RowRange {
            row_start: 2,
            row_end: 3,
        }
    );
    assert_eq!(out.columns[0].denominator, 2);
    assert_eq!(out.columns[0].consensus_pct, Some(50.0));
}

#[test]
fn residue_length_between_coords_matches_python_behavior() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = residue_length_between_coords(&msa, 0, 4, 0, 2).unwrap();
    assert_eq!(out.returned_count, 2);
    assert_eq!(out.items[0].residue_length, 3);
    assert_eq!(out.items[1].residue_length, 3);
}

#[test]
fn consensus_tsv_formats_expected_rows() {
    let tsv = consensus_tsv(&[1, 2], &[Some(50.0), None], &[Some('A'), None]);
    assert!(tsv.contains("indices:\t1\t2"));
    assert!(tsv.contains("consensus_pct:\t50.0\tNA"));
    assert!(tsv.contains("consensus_aa:\tA\t-"));
}

#[test]
fn yaml_rendering_uses_clean_document_shape() {
    let msa = load_msa(&fixture_path("aligned.fasta")).unwrap();
    let out = list_sequences(&msa, 0, 2).unwrap();
    let yaml = to_yaml(&out).unwrap();
    assert!(yaml.contains("total_sequences: 3"));
    assert!(!yaml.starts_with("---"));
}

#[test]
fn simple_errors_render_to_yaml() {
    let yaml = CliError::InvalidArgument("bad range".to_string())
        .render(crate::OutputFormat::Yaml)
        .unwrap();
    assert!(yaml.contains("error_code: INVALID_ARGUMENT"));
    assert!(yaml.contains("message: bad range"));
}
