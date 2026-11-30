//! Integration tests for FA(3) rendering.
//!
//! `rendered_xml_passes_official_xsd` validates the rendered XML against the
//! official FA(3) XSD via `scripts/validate-fa3.sh`. It is never skipped: a
//! missing `xmllint`, a failed schema download or a hash mismatch fails it.

use std::path::{Path, PathBuf};
use std::process::Command;

use ksef_core::{fa3, load_invoice};

/// Workspace root: `ksef-core/..`.
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("ksef-core has a parent directory")
        .to_path_buf()
}

/// Render the invoice config at `config` and write the XML into Cargo's
/// per-test temp dir under `name`. Returns the written path.
fn render_to_tmp(config: &Path, name: &str) -> PathBuf {
    let invoice = load_invoice(config)
        .unwrap_or_else(|e| panic!("loading {}: {e}", config.display()));
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&out, fa3::render(&invoice))
        .unwrap_or_else(|e| panic!("writing {}: {e}", out.display()));
    out
}

#[test]
fn rendered_xml_passes_official_xsd() {
    let root = workspace_root();
    let files = [
        render_to_tmp(
            &root.join("ksef-core/tests/fixtures/sample.toml"),
            "sample.fa3.xml",
        ),
        render_to_tmp(&root.join("template.example.toml"), "template.fa3.xml"),
    ];

    let output = Command::new("sh")
        .arg(root.join("scripts/validate-fa3.sh"))
        .args(&files)
        .output()
        .expect("failed to run `sh` for scripts/validate-fa3.sh");

    assert!(
        output.status.success(),
        "FA(3) XSD validation failed (exit {:?}):\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}
