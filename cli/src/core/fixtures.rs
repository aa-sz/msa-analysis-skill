use std::path::{Path, PathBuf};

pub fn fixture_path(name: &str) -> String {
    let roots = [
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    ];

    for root in roots {
        if let Some(base) = find_workspace_data_dir(&root) {
            return base.join(name).display().to_string();
        }
    }

    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("msa_analysis")
        .join("tests")
        .join("data")
        .join(name)
        .display()
        .to_string()
}

fn find_workspace_data_dir(start: &Path) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    for ancestor in start.ancestors() {
        candidates.push(ancestor.join("msa_analysis").join("tests").join("data"));
        candidates.push(
            ancestor
                .join("..")
                .join("msa_analysis")
                .join("tests")
                .join("data"),
        );
        candidates.push(
            ancestor
                .join("old_mcp_msa_analysis")
                .join("msa_analysis")
                .join("tests")
                .join("data"),
        );
        candidates.push(
            ancestor
                .join("..")
                .join("old_mcp_msa_analysis")
                .join("msa_analysis")
                .join("tests")
                .join("data"),
        );
    }

    candidates.into_iter().find(|candidate| candidate.exists())
}
