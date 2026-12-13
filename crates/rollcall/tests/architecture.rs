use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn all_violations(metadata: &Value) -> Vec<String> {
    let mut violations = vec![];
    violations.extend(member_violations(metadata));
    violations.extend(normal_edge_violations(metadata));
    violations
}

fn member_violations(metadata: &Value) -> Vec<String> {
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

    violations
}

fn normal_edge_violations(metadata: &Value) -> Vec<String> {
    let mut violations: Vec<String> = vec![];

    // Write down expected edges (from, to)
    let mut expected = BTreeSet::new();
    expected.insert(("rollcall", "rollcall-core"));
    expected.insert(("rollcall", "rollcall-inspection"));
    expected.insert(("rollcall", "rollcall-persistence"));
    expected.insert(("rollcall-persistence", "rollcall-core"));
    expected.insert(("rollcall-inspection", "rollcall-core"));

    let packages = metadata["packages"]
        .as_array()
        .expect("`packages` to be a key in the metadata");

    // Collect the actual edges
    let mut found = BTreeSet::new();
    for package in packages {
        let from = package["name"].as_str().expect("`name` to be a key");
        let dependencies = package["dependencies"]
            .as_array()
            .expect("`dependencies` to be a key");
        for dep in dependencies {
            let to = dep["name"].as_str().expect("`name` to be a key");
            if !dep["path"].is_null() && dep["kind"].is_null() {
                found.insert((from, to));
            }
        }
    }

    // Report missing edges
    for name in expected.difference(&found) {
        violations.push(format!("missing edge: `{name:?}`"));
    }

    // Report unexpected edges
    for name in found.difference(&expected) {
        violations.push(format!("unexpected edge: `{name:?}`"));
    }

    violations
}

fn path_dep(name: &str) -> Value {
    json!({ "name": name, "kind": null, "path": format!("/mock/{name}") })
}

fn registry_dep(name: &str) -> Value {
    json!({ "name": name, "kind": null })
}

fn path_dev_dep(name: &str) -> Value {
    json!({ "name": name, "kind": "dev", "path": format!("/mock/{name}") })
}

fn package(name: &str, dependencies: Vec<Value>) -> Value {
    json!({ "name": name, "dependencies": dependencies })
}

fn valid_packages() -> Vec<Value> {
    vec![
        package(
            "rollcall",
            vec![
                registry_dep("clap"),
                path_dep("rollcall-core"),
                path_dep("rollcall-inspection"),
                path_dep("rollcall-persistence"),
            ],
        ),
        package("rollcall-core", vec![]),
        package("rollcall-inspection", vec![path_dep("rollcall-core")]),
        package("rollcall-persistence", vec![path_dep("rollcall-core")]),
    ]
}

/// Returns the `dependencies` array of the package called `name`, for a test to edit in place.
///
/// # Panics
///
/// Panics if no package in `packages` is called `name`, or if that package has no
/// `dependencies` array.
fn dependencies_mut<'a>(packages: &'a mut [Value], name: &str) -> &'a mut Vec<Value> {
    packages
        .iter_mut()
        .find(|package| package["name"] == name)
        .expect("package should be in the mock")["dependencies"]
        .as_array_mut()
        .expect("`dependencies` should be an array")
}

fn mock_metadata(packages: Vec<Value>) -> Value {
    json!({ "packages": packages })
}

#[test]
fn all_violations_accepts_valid_workspace() {
    let res = all_violations(&mock_metadata(valid_packages()));
    assert_eq!(res, Vec::<String>::new());
}

#[test]
fn member_violations_reports_unexpected_member() {
    let mut packages = valid_packages();
    packages.push(package("xtask", vec![]));

    let res = member_violations(&mock_metadata(packages));
    assert_eq!(res, vec!["unexpected workspace_member: `xtask`"]);
}

#[test]
fn member_violations_reports_missing_member() {
    let mut packages = valid_packages();
    packages.retain(|package| package["name"] != "rollcall-inspection");

    let res = member_violations(&mock_metadata(packages));
    assert_eq!(res, vec!["missing workspace_member: `rollcall-inspection`"]);
}

#[test]
fn normal_edge_violations_reports_unexpected_edge() {
    let mut packages = valid_packages();
    dependencies_mut(&mut packages, "rollcall-inspection").push(path_dep("rollcall-persistence"));

    let res = normal_edge_violations(&mock_metadata(packages));
    assert_eq!(
        res,
        vec![r#"unexpected edge: `("rollcall-inspection", "rollcall-persistence")`"#]
    );
}

#[test]
fn normal_edge_violations_reports_missing_edge() {
    let mut packages = valid_packages();
    dependencies_mut(&mut packages, "rollcall-persistence").clear();

    let res = normal_edge_violations(&mock_metadata(packages));
    assert_eq!(
        res,
        vec![r#"missing edge: `("rollcall-persistence", "rollcall-core")`"#]
    );
}

#[test]
fn normal_edge_violations_ignores_registry_and_dev_dependencies() {
    let mut packages = valid_packages();
    let dependencies = dependencies_mut(&mut packages, "rollcall-inspection");
    dependencies.push(registry_dep("thiserror"));
    dependencies.push(path_dev_dep("rollcall-persistence"));

    let res = normal_edge_violations(&mock_metadata(packages));
    assert_eq!(res, Vec::<String>::new());
}

#[test]
fn all_violations_reports_every_rule() {
    let mut packages = valid_packages();
    dependencies_mut(&mut packages, "rollcall-inspection").push(path_dep("rollcall-persistence"));
    packages.push(package("xtask", vec![]));

    let res = all_violations(&mock_metadata(packages));
    assert_eq!(
        res,
        vec![
            "unexpected workspace_member: `xtask`",
            r#"unexpected edge: `("rollcall-inspection", "rollcall-persistence")`"#,
        ]
    );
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
    let res = all_violations(&metadata);
    assert!(res.is_empty(), "{res:#?}");
}
