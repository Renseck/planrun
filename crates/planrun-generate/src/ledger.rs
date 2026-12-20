//! The ledger (D122): `<scratch>/ledger.json`, the tasks that passed in any run of the scratch,
//! by fingerprint. The next `generate` reuses the leading tasks it holds, as `--since` does,
//! without a previous plan: a failed run writes no plan, but its passed tasks are recorded.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The most records a ledger keeps; past it, the oldest by `at` go.
pub const MAX_RECORDS: usize = 500;

/// The file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ledger {
    /// Always 1.
    pub schema: u32,
    /// The base commit every record ran from, full id.
    pub base: String,
    /// One per (task, fingerprint).
    pub records: Vec<Entry>,
}

/// A task that passed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The task's id.
    pub task: String,
    /// Its fingerprint (D105).
    pub fingerprint: String,
    /// The planrun version that ran it: its summary code made the lines.
    pub planrun: String,
    /// The DevReady version that classed it, when there was one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub devready: Option<String>,
    /// When the run recorded it, UTC (`2026-12-20T13:27:37Z`).
    pub at: String,
    /// Each script's summary lines by `<step>.<action>`, from 1; a script without lines is left
    /// out.
    #[serde(default)]
    pub lines: BTreeMap<String, String>,
}

/// What a reused prefix brings: how many tasks, their scripts' lines by (task, step, action)
/// from 0, and the dates (`2026-12-20`) of the runs they come from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reuse {
    /// How many leading tasks.
    pub count: usize,
    /// Their lines.
    pub lines: HashMap<(String, usize, usize), String>,
    /// The runs' dates, sorted, each once.
    pub dates: Vec<String>,
}

impl Ledger {
    /// An empty ledger for `base`.
    pub fn new(base: &str) -> Ledger {
        Ledger {
            schema: 1,
            base: base.to_owned(),
            records: Vec::new(),
        }
    }

    /// Reads the ledger at `path` for `base`: a missing or unreadable file, another schema or
    /// another base gives an empty one, which the next write replaces.
    pub fn read(path: &Path, base: &str) -> Ledger {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str::<Ledger>(&t).ok())
            .filter(|l| l.schema == 1 && l.base == base)
            .unwrap_or_else(|| Ledger::new(base))
    }

    /// Writes it whole to a temporary file beside `path` and renames that over `path`.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, format!("{text}\n"))?;
        std::fs::rename(&temp, path)
    }

    /// Adds `entry`, replacing the record of the same task and fingerprint; past
    /// [`MAX_RECORDS`], the oldest go.
    pub fn record(&mut self, entry: Entry) {
        self.forget(&entry.task, &entry.fingerprint);
        self.records.push(entry);
        if self.records.len() > MAX_RECORDS {
            self.records.sort_by(|a, b| a.at.cmp(&b.at));
            let excess = self.records.len() - MAX_RECORDS;
            self.records.drain(..excess);
        }
    }

    /// Removes the record of `task` with `fingerprint`: it failed, so it is not reused.
    pub fn forget(&mut self, task: &str, fingerprint: &str) {
        self.records
            .retain(|r| !(r.task == task && r.fingerprint == fingerprint));
    }

    /// The record of `task` with `fingerprint`, run by this planrun with this DevReady.
    pub fn find(
        &self,
        task: &str,
        fingerprint: &str,
        planrun: &str,
        devready: Option<&str>,
    ) -> Option<&Entry> {
        self.records.iter().find(|r| {
            r.task == task
                && r.fingerprint == fingerprint
                && r.planrun == planrun
                && r.devready.as_deref() == devready
        })
    }

    /// The leading tasks of `ids` (with their `fingerprints`) that it holds, in order, never
    /// with a gap.
    pub fn reuse(
        &self,
        ids: &[String],
        fingerprints: &[String],
        planrun: &str,
        devready: Option<&str>,
    ) -> Reuse {
        let mut reuse = Reuse::default();
        for (id, fp) in ids.iter().zip(fingerprints) {
            let Some(entry) = self.find(id, fp, planrun, devready) else {
                break;
            };
            reuse.count += 1;
            for (key, text) in &entry.lines {
                if let Some((s, a)) = position(key) {
                    reuse.lines.insert((id.clone(), s, a), text.clone());
                }
            }
            let date = entry.at.get(..10).unwrap_or(&entry.at).to_owned();
            if !reuse.dates.contains(&date) {
                reuse.dates.push(date);
            }
        }
        reuse.dates.sort();
        reuse
    }
}

/// `<step>.<action>` from 1, for (step, action) from 0.
pub fn key(step: usize, action: usize) -> String {
    format!("{}.{}", step + 1, action + 1)
}

/// (step, action) from 0, for `<step>.<action>` from 1.
fn position(key: &str) -> Option<(usize, usize)> {
    let (s, a) = key.split_once('.')?;
    Some((
        s.parse::<usize>().ok()?.checked_sub(1)?,
        a.parse::<usize>().ok()?.checked_sub(1)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(task: &str, fp: &str, at: &str) -> Entry {
        Entry {
            task: task.to_owned(),
            fingerprint: fp.to_owned(),
            planrun: "0.5.0".to_owned(),
            devready: None,
            at: at.to_owned(),
            lines: BTreeMap::from([(key(2, 1), "gate exit code: 0\n".to_owned())]),
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn the_leading_recorded_tasks_are_reused_without_a_gap() {
        let mut l = Ledger::new("b");
        l.record(entry("P1-T1", "a1", "2026-12-19T10:00:00Z"));
        l.record(entry("P1-T2", "a2", "2026-12-20T10:00:00Z"));
        l.record(entry("P1-T4", "a4", "2026-12-20T11:00:00Z"));
        let ids = ids(&["P1-T1", "P1-T2", "P1-T3", "P1-T4"]);
        let fps = ids_fp(&["a1", "a2", "a3", "a4"]);
        let r = l.reuse(&ids, &fps, "0.5.0", None);
        assert_eq!(r.count, 2);
        assert_eq!(r.dates, ["2026-12-19", "2026-12-20"]);
        assert_eq!(
            r.lines.get(&("P1-T2".to_owned(), 2, 1)).map(String::as_str),
            Some("gate exit code: 0\n")
        );
    }

    fn ids_fp(fps: &[&str]) -> Vec<String> {
        ids(fps)
    }

    #[test]
    fn another_fingerprint_version_or_devready_is_not_reused() {
        let mut l = Ledger::new("b");
        l.record(entry("P1-T1", "a1", "2026-12-20T10:00:00Z"));
        let one = ids(&["P1-T1"]);
        assert_eq!(l.reuse(&one, &ids_fp(&["zz"]), "0.5.0", None).count, 0);
        assert_eq!(l.reuse(&one, &ids_fp(&["a1"]), "0.5.1", None).count, 0);
        assert_eq!(
            l.reuse(&one, &ids_fp(&["a1"]), "0.5.0", Some("1.28.0"))
                .count,
            0
        );
        assert_eq!(l.reuse(&one, &ids_fp(&["a1"]), "0.5.0", None).count, 1);
    }

    #[test]
    fn a_failure_forgets_and_a_new_pass_replaces() {
        let mut l = Ledger::new("b");
        l.record(entry("P1-T1", "a1", "2026-12-20T10:00:00Z"));
        l.record(entry("P1-T1", "a1", "2026-12-20T11:00:00Z"));
        assert_eq!(l.records.len(), 1);
        assert_eq!(l.records[0].at, "2026-12-20T11:00:00Z");
        l.forget("P1-T1", "a1");
        assert!(l.records.is_empty());
    }

    #[test]
    fn the_oldest_records_go_past_the_cap() {
        let mut l = Ledger::new("b");
        for n in 0..=MAX_RECORDS {
            l.record(entry(
                &format!("P1-T{n}"),
                "f",
                &format!("2026-12-20T10:{:02}:{:02}Z", n / 60 % 60, n % 60),
            ));
        }
        assert_eq!(l.records.len(), MAX_RECORDS);
        assert!(!l.records.iter().any(|r| r.task == "P1-T0"));
    }

    #[test]
    fn it_reads_back_and_another_base_starts_empty() {
        let dir = std::env::temp_dir().join(format!("planrun-ledger-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let path = dir.join("ledger.json");
        let mut l = Ledger::new("b");
        l.record(entry("P1-T1", "a1", "2026-12-20T10:00:00Z"));
        l.write(&path).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(Ledger::read(&path, "b"), l);
        assert_eq!(Ledger::read(&path, "other"), Ledger::new("other"));
        std::fs::write(&path, "not json").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(Ledger::read(&path, "b"), Ledger::new("b"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
