use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn find_violations(metadata: &Value) -> Vec<String> {
    // Start with an empty list
    let mut violations: Vec<String> = vec![];

    // Write down expected names
    let mut expected = BTreeSet::new();
    expected.insert("rollcall");
    expected.insert("rollcall-core");
    expected.insert("rollcall-inspection");
    expected.insert("rollcall-persistence");

    let packages = metadata["packages"]
        .as_array()
        .expect("`packages` to be a key in the metadata");

    // Collect the actual names
    let found: BTreeSet<&str> = packages
        .iter()
        .map(|item| item["name"].as_str().expect("`name` to be a key"))
        .collect();

    // Report missing members
    for name in expected.difference(&found) {
        violations.push(format!("missing workspace_member: `{name}`"));
    }

    // Report unexpected members
    for name in found.difference(&expected) {
        violations.push(format!("unexpected workspace_member: `{name}`"));
    }

    // Return the list
    violations
}

fn mock_metadata_with_violations() -> Value {
    let metadata = json!({ "packages": [ { "name": "rollcall" }, { "name": "xtask" } ] });
    metadata
}

#[test]
fn find_violations_reports_unexpected_members() {
    let res = find_violations(&mock_metadata_with_violations());
    assert!(res.contains(&"unexpected workspace_member: `xtask`".to_string()));
}

#[test]
fn find_violations_reports_missing_members() {
    let res = find_violations(&mock_metadata_with_violations());
    assert!(res.contains(&"missing workspace_member: `rollcall-core`".to_string()));
    assert!(res.contains(&"missing workspace_member: `rollcall-inspection`".to_string()));
    assert!(res.contains(&"missing workspace_member: `rollcall-persistence`".to_string()));

    // rollcall should exist in the mock
    assert!(!res.contains(&"missing workspace_member: `rollcall`".to_string()));
}

#[test]
fn workspace_dependency_graph_matches_spec() {
    // Step 1: Find the workspace manifest
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let root_manifest_parent_path = Path::new(manifest_dir)
        .parent()
        .expect("Manifest dir should have parent")
        .parent()
        .expect("Manifest dir should have parent");
    let root_manifest_file_path: PathBuf = root_manifest_parent_path.join("Cargo.toml");

    // Step 2: run Cargo
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--no-deps", // REQUIRED: leaves external crates out of `packages`
            "--format-version=1",
            "--locked",
            "--offline",
            "--manifest-path",
            root_manifest_file_path.to_str().unwrap(),
        ])
        .output()
        .expect("cargo metadata should have run");

    // Step 3: Check it worked
    if !output.status.success() {
        panic!(
            "cargo metadata did not exit successfully: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(!output.stdout.is_empty(), "cargo metadata output was empty");

    // Step 4: Parse the JSON
    let metadata: Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata output is valid JSON");

    // Step 5: Assert no violations
    let res = find_violations(&metadata);
    assert!(res.is_empty(), "{res:#?}");
}
