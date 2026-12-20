//! The prune jobs (D125): where the scratch area is, and a removal that leaves the rest.

use super::*;

fn ctx(env: Vec<(OsString, OsString)>) -> Context {
    Context {
        root: PathBuf::from("."),
        git_dir: PathBuf::from(".git"),
        repo: "greeter".to_owned(),
        target: "greeter".to_owned(),
        listing: Listing::Dir(PathBuf::from("plans")),
        plans_label: "plans".to_owned(),
        version: "0.1.0".to_owned(),
        env,
        discovery: Discovery::default(),
    }
}

/// A scratch folder `name` under `area`, with its `scratch.toml`.
fn scratch_in(area: &Path, name: &str) -> Scratch {
    let dir = area.join(name);
    std::fs::create_dir_all(dir.join(scratch::CLONE)).unwrap_or_else(|e| panic!("{e}"));
    let info = format!(
        "schema = 1\norigin = \"/src/greeter\"\nbase = \"{}\"\nplan = \"p\"\ncreated = 1\n",
        "0".repeat(40)
    );
    std::fs::write(dir.join(scratch::INFO), info).unwrap_or_else(|e| panic!("{e}"));
    scratch::open(&dir).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_scratch_area_comes_from_the_context_s_variables_first() {
    let var = (
        OsString::from("PLANRUN_SCRATCH_DIR"),
        OsString::from("/fixture/scratch"),
    );
    assert_eq!(
        ctx(vec![var]).scratch_area(),
        Some(PathBuf::from("/fixture/scratch"))
    );
}

#[test]
fn prune_removes_the_clones_it_was_given_and_no_other() {
    let area = std::env::temp_dir().join(format!("planrun-tui-prune-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&area);
    let (a, b) = (
        scratch_in(&area, "greeter-a"),
        scratch_in(&area, "greeter-b"),
    );
    let done = Job::Prune(vec![a.clone()]).run(&ctx(Vec::new()));
    let Done::Pruned(results) = done else {
        panic!("not a prune result");
    };
    assert_eq!(results, [(a.clone(), Ok(()))]);
    assert!(!a.dir.exists(), "the clone given is gone");
    assert!(b.dir.join(scratch::INFO).is_file(), "the other stays");
    let _ = std::fs::remove_dir_all(&area);
}
