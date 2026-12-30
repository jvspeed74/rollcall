use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const WORKSPACE_MEMBERS: [&str; 10] = [
    "rollcall",
    "rollcall-attendance",
    "rollcall-backup",
    "rollcall-config",
    "rollcall-core",
    "rollcall-declarations",
    "rollcall-detection",
    "rollcall-inspection",
    "rollcall-persistence",
    "rollcall-report",
];

/// The allowed normal dependencies between workspace members, as `(from, to)`.
///
/// Do not add these edges, although listing one here would make the test pass:
///
/// - From `rollcall-declarations` to `rollcall-detection`, directly or through another crate. A
///   declaration must not be able to refer to an observation.
/// - From any crate except `rollcall` to `rollcall-inspection`, which holds the `unsafe` code, or to
///   `rollcall-persistence`, which holds the SQLite code.
///
/// The test does not check dependencies on crates outside the workspace. Review those by hand:
///
/// - `rusqlite` belongs only in `rollcall-persistence`.
/// - `toml` belongs only in `rollcall-config`.
/// - `jiff` belongs only in `rollcall-core` and `rollcall-persistence`, except as a dev-dependency.
const NORMAL_EDGES: [(&str, &str); 28] = [
    ("rollcall", "rollcall-attendance"),
    ("rollcall", "rollcall-config"),
    ("rollcall", "rollcall-core"),
    ("rollcall", "rollcall-declarations"),
    ("rollcall", "rollcall-detection"),
    ("rollcall", "rollcall-inspection"),
    ("rollcall", "rollcall-persistence"),
    ("rollcall", "rollcall-report"),
    ("rollcall-attendance", "rollcall-core"),
    ("rollcall-attendance", "rollcall-declarations"),
    ("rollcall-attendance", "rollcall-detection"),
    ("rollcall-backup", "rollcall-core"),
    ("rollcall-config", "rollcall-attendance"),
    ("rollcall-config", "rollcall-detection"),
    ("rollcall-declarations", "rollcall-core"),
    ("rollcall-detection", "rollcall-core"),
    ("rollcall-persistence", "rollcall-attendance"),
    ("rollcall-persistence", "rollcall-backup"),
    ("rollcall-persistence", "rollcall-config"),
    ("rollcall-persistence", "rollcall-core"),
    ("rollcall-persistence", "rollcall-declarations"),
    ("rollcall-persistence", "rollcall-detection"),
    ("rollcall-inspection", "rollcall-detection"),
    ("rollcall-report", "rollcall-attendance"),
    ("rollcall-report", "rollcall-backup"),
    ("rollcall-report", "rollcall-core"),
    ("rollcall-report", "rollcall-declarations"),
    ("rollcall-report", "rollcall-detection"),
];

/// Returns the `packages` array of `cargo metadata` output.
///
/// # Panics
///
/// Panics if `metadata` has no `packages` array.
fn packages(metadata: &Value) -> &[Value] {
    metadata["packages"]
        .as_array()
        .expect("`packages` to be a key in the metadata")
}

fn all_violations(metadata: &Value) -> Vec<String> {
    let mut violations = vec![];
    violations.extend(member_violations(metadata));
    violations.extend(normal_edge_violations(metadata));
    violations
}

fn member_violations(metadata: &Value) -> Vec<String> {
    let mut violations: Vec<String> = vec![];

    let expected = BTreeSet::from(WORKSPACE_MEMBERS);

    // Collect the actual names
    let found: BTreeSet<&str> = packages(metadata)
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

    let expected = BTreeSet::from(NORMAL_EDGES);

    // Collect the actual edges
    let mut found = BTreeSet::new();
    for package in packages(metadata) {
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
    for edge in expected.difference(&found) {
        violations.push(format!("missing edge: `{edge:?}`"));
    }

    // Report unexpected edges
    for edge in found.difference(&expected) {
        violations.push(format!("unexpected edge: `{edge:?}`"));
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

#[expect(
    clippy::needless_pass_by_value,
    reason = "call sites build the Vec inline"
)]
fn package(name: &str, dependencies: Vec<Value>) -> Value {
    json!({ "name": name, "dependencies": dependencies })
}

fn valid_packages() -> Vec<Value> {
    vec![
        package(
            "rollcall",
            vec![
                registry_dep("clap"),
                path_dep("rollcall-attendance"),
                path_dep("rollcall-config"),
                path_dep("rollcall-core"),
                path_dep("rollcall-declarations"),
                path_dep("rollcall-detection"),
                path_dep("rollcall-inspection"),
                path_dep("rollcall-persistence"),
                path_dep("rollcall-report"),
            ],
        ),
        package(
            "rollcall-attendance",
            vec![
                path_dep("rollcall-core"),
                path_dep("rollcall-declarations"),
                path_dep("rollcall-detection"),
            ],
        ),
        package("rollcall-backup", vec![path_dep("rollcall-core")]),
        package(
            "rollcall-config",
            vec![
                path_dep("rollcall-attendance"),
                path_dep("rollcall-detection"),
            ],
        ),
        package("rollcall-core", vec![]),
        package("rollcall-declarations", vec![path_dep("rollcall-core")]),
        package("rollcall-detection", vec![path_dep("rollcall-core")]),
        package("rollcall-inspection", vec![path_dep("rollcall-detection")]),
        package(
            "rollcall-persistence",
            vec![
                path_dep("rollcall-attendance"),
                path_dep("rollcall-backup"),
                path_dep("rollcall-config"),
                path_dep("rollcall-core"),
                path_dep("rollcall-declarations"),
                path_dep("rollcall-detection"),
            ],
        ),
        package(
            "rollcall-report",
            vec![
                path_dep("rollcall-attendance"),
                path_dep("rollcall-backup"),
                path_dep("rollcall-core"),
                path_dep("rollcall-declarations"),
                path_dep("rollcall-detection"),
            ],
        ),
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

#[expect(
    clippy::needless_pass_by_value,
    reason = "call sites build the Vec inline"
)]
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
        vec![
            r#"missing edge: `("rollcall-persistence", "rollcall-attendance")`"#,
            r#"missing edge: `("rollcall-persistence", "rollcall-backup")`"#,
            r#"missing edge: `("rollcall-persistence", "rollcall-config")`"#,
            r#"missing edge: `("rollcall-persistence", "rollcall-core")`"#,
            r#"missing edge: `("rollcall-persistence", "rollcall-declarations")`"#,
            r#"missing edge: `("rollcall-persistence", "rollcall-detection")`"#,
        ]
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

fn workspace_root() -> PathBuf {
    // Find the workspace manifest
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    Path::new(manifest_dir)
        .parent()
        .expect("Manifest dir should have parent")
        .parent()
        .expect("Manifest dir should have parent")
        .to_path_buf()
}

fn cargo_metadata(root: &Path) -> Value {
    let root_manifest_file_path: PathBuf = root.join("Cargo.toml");

    // Run Cargo
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--no-deps", // REQUIRED: leaves external crates out of `packages`
            "--format-version=1",
            "--locked",
            "--offline",
        ])
        .arg("--manifest-path")
        .arg(&root_manifest_file_path)
        .output()
        .expect("cargo metadata should have run");

    // Check it worked
    assert!(
        output.status.success(),
        "cargo metadata did not exit successfully: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.stdout.is_empty(), "cargo metadata output was empty");

    // Parse the JSON
    serde_json::from_slice(&output.stdout).expect("cargo metadata output is valid JSON")
}

#[test]
fn workspace_dependency_graph_matches_spec() {
    let metadata = cargo_metadata(&workspace_root());

    let res = all_violations(&metadata);
    assert!(res.is_empty(), "{res:#?}");
}
