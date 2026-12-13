use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn find_all_violations(metadata: &Value) -> Vec<String> {
    let mut violations = vec![];
    violations.extend(find_package_violations(metadata));
    violations.extend(find_dependency_violations(metadata));
    violations
}

fn find_package_violations(metadata: &Value) -> Vec<String> {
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

fn find_dependency_violations(metadata: &Value) -> Vec<String> {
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

fn local_dep(name: &str) -> Value {
    json!({ "name": name, "kind": null, "path": format!("/mock/{name}") })
}

fn external_dep(name: &str) -> Value {
    json!({ "name": name, "kind": null })
}

fn dev_dep(name: &str) -> Value {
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
                external_dep("clap"),
                local_dep("rollcall-core"),
                local_dep("rollcall-inspection"),
                local_dep("rollcall-persistence"),
            ],
        ),
        package("rollcall-core", vec![]),
        package("rollcall-inspection", vec![local_dep("rollcall-core")]),
        package("rollcall-persistence", vec![local_dep("rollcall-core")]),
    ]
}

/// Returns the `dependencies` array of the package called `name`, for a test to edit in place.
///
/// # Panics
///
/// Panics if no package in `packages` is called `name`, or if that package has no
/// `dependencies` array.
fn dependencies_of<'a>(packages: &'a mut [Value], name: &str) -> &'a mut Vec<Value> {
    packages
        .iter_mut()
        .find(|package| package["name"] == name)
        .expect("package should be in the mock")["dependencies"]
        .as_array_mut()
        .expect("`dependencies` should be an array")
}

fn metadata(packages: Vec<Value>) -> Value {
    json!({ "packages": packages })
}

#[test]
fn valid_workspace_has_no_violations() {
    let res = find_all_violations(&metadata(valid_packages()));
    assert_eq!(res, Vec::<String>::new());
}

#[test]
fn find_package_violations_reports_unexpected_members() {
    let mut packages = valid_packages();
    packages.push(package("xtask", vec![]));

    let res = find_package_violations(&metadata(packages));
    assert_eq!(res, vec!["unexpected workspace_member: `xtask`"]);
}

#[test]
fn find_package_violations_reports_missing_members() {
    let mut packages = valid_packages();
    packages.retain(|package| package["name"] != "rollcall-inspection");

    let res = find_package_violations(&metadata(packages));
    assert_eq!(res, vec!["missing workspace_member: `rollcall-inspection`"]);
}

#[test]
fn find_dependency_violations_reports_unexpected_edges() {
    let mut packages = valid_packages();
    dependencies_of(&mut packages, "rollcall-inspection").push(local_dep("rollcall-persistence"));

    let res = find_dependency_violations(&metadata(packages));
    assert_eq!(
        res,
        vec![r#"unexpected edge: `("rollcall-inspection", "rollcall-persistence")`"#]
    );
}

#[test]
fn find_dependency_violations_reports_missing_edges() {
    let mut packages = valid_packages();
    dependencies_of(&mut packages, "rollcall-persistence").clear();

    let res = find_dependency_violations(&metadata(packages));
    assert_eq!(
        res,
        vec![r#"missing edge: `("rollcall-persistence", "rollcall-core")`"#]
    );
}

#[test]
fn find_dependency_violations_ignores_external_and_dev_dependencies() {
    let mut packages = valid_packages();
    let dependencies = dependencies_of(&mut packages, "rollcall-inspection");
    dependencies.push(external_dep("thiserror"));
    dependencies.push(dev_dep("rollcall-persistence"));

    let res = find_dependency_violations(&metadata(packages));
    assert_eq!(res, Vec::<String>::new());
}

#[test]
fn find_all_violations_reports_both_rules() {
    let mut packages = valid_packages();
    dependencies_of(&mut packages, "rollcall-inspection").push(local_dep("rollcall-persistence"));
    packages.push(package("xtask", vec![]));

    let res = find_all_violations(&metadata(packages));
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
    let res = find_all_violations(&metadata);
    assert!(res.is_empty(), "{res:#?}");
}
