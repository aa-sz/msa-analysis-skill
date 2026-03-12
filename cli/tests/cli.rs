use msa_analysis_cli::fixture_path;
use std::process::Command;

#[test]
fn cli_defaults_to_text_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_msa-analysis-cli"))
        .args([
            "list-sequences",
            &fixture_path("aligned.fasta"),
            "--seq",
            "1-2",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("seq\theader"));
    assert!(!stdout.contains('{'));
}

#[test]
fn cli_supports_yaml_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_msa-analysis-cli"))
        .args([
            "--format",
            "yaml",
            "column-distribution",
            &fixture_path("aligned.fasta"),
            "--col",
            "2",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("mode: single"));
    assert!(stdout.contains("col: 2"));
}

#[test]
fn cli_column_distribution_range_outputs_tsv_matrix() {
    let output = Command::new(env!("CARGO_BIN_EXE_msa-analysis-cli"))
        .args([
            "column-distribution",
            &fixture_path("aligned.fasta"),
            "--col",
            "1-3",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("col\t-\tA\tC\tD"));
    assert!(stdout.contains("1\t0.000\t1.000\t0.000\t0.000"));
}

#[test]
fn cli_errors_use_stderr_in_text_mode() {
    let output = Command::new(env!("CARGO_BIN_EXE_msa-analysis-cli"))
        .args([
            "list-sequences",
            &fixture_path("aligned.fasta"),
            "--seq",
            "0-1",
        ])
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8(output.stdout).unwrap().trim().is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("must be >= 1"));
}

#[test]
fn cli_errors_use_yaml_when_requested() {
    let output = Command::new(env!("CARGO_BIN_EXE_msa-analysis-cli"))
        .args([
            "--format",
            "yaml",
            "list-sequences",
            &fixture_path("aligned.fasta"),
            "--seq",
            "0-1",
        ])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("error_code: INVALID_ARGUMENT"));
    assert!(stderr.contains("message:"));
}
