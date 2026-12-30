//! The history of changes and the measurement taken before the first one.
//! Both are only information: nothing here is ever used to undo.

use crate::cleanup::{self, Cleaned};
use crate::engine::{Outcome, HOME};
use crate::registry::{Hive, RawValue, Registry};
use crate::usage::Usage;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::io;

const HISTORY: &str = "History";
const BASELINE: &str = "Before";
const MAX_ENTRIES: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Apply,
    Undo,
    /// Files deleted for good.
    Clean,
    /// A program was uninstalled.
    Uninstall,
    /// What it left behind was removed.
    Leftovers,
    /// A program no longer starts with Windows, or does again.
    StartupOff,
    StartupOn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Seconds since 1970.
    pub at: u64,
    pub id: String,
    pub kind: Kind,
    pub ok: bool,
    /// Only when files were removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Name of the program, as it was: it is not in any catalog.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Baseline {
    pub at: u64,
    pub usage: Usage,
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub(crate) fn load<T: DeserializeOwned>(registry: &impl Registry, name: &str) -> Option<T> {
    let raw = registry.read(&Hive::Machine, HOME, name).ok()??;
    serde_json::from_str(&raw.as_string()?).ok()
}

pub(crate) fn store(
    registry: &impl Registry,
    name: &str,
    value: &impl Serialize,
) -> io::Result<()> {
    let raw = RawValue::string(&serde_json::to_string(value)?);
    registry.write(&Hive::Machine, HOME, name, &raw)
}

/// Newest first.
pub fn history(registry: &impl Registry) -> Vec<Entry> {
    load(registry, HISTORY).unwrap_or_default()
}

/// Adds what really happened. Skips settings where there was nothing to do.
pub fn record(
    registry: &impl Registry,
    kind: Kind,
    outcomes: &[Outcome],
    at: u64,
) -> io::Result<()> {
    let entries = outcomes
        .iter()
        .filter(|o| o.changed || o.problem.is_some())
        .filter(|o| crate::catalog::find(&o.id).is_some())
        .map(|o| Entry {
            at,
            id: o.id.clone(),
            kind,
            ok: o.changed,
            bytes: None,
            name: None,
        });
    add(registry, entries.collect())
}

/// Adds what was deleted. Skips places where there was nothing to delete.
pub fn record_clean(registry: &impl Registry, cleaned: &[Cleaned], at: u64) -> io::Result<()> {
    let entries = cleaned
        .iter()
        .filter(|c| c.size.files > 0 || c.problem.is_some())
        .filter(|c| cleanup::find(&c.id).is_some())
        .map(|c| Entry {
            at,
            id: c.id.clone(),
            kind: Kind::Clean,
            ok: c.problem.is_none(),
            bytes: Some(c.size.bytes),
            name: None,
        });
    add(registry, entries.collect())
}

/// Adds a program that was uninstalled, or its leftovers. `id` is the one of the
/// copy of its keys, if there is one.
pub fn record_program(
    registry: &impl Registry,
    kind: Kind,
    id: &str,
    name: &str,
    bytes: Option<u64>,
) -> io::Result<()> {
    let entry = Entry {
        at: now(),
        id: id.to_owned(),
        kind,
        ok: true,
        bytes,
        name: Some(name.chars().take(120).collect()),
    };
    add(registry, vec![entry])
}

fn add(registry: &impl Registry, mut entries: Vec<Entry>) -> io::Result<()> {
    if entries.is_empty() {
        return Ok(());
    }
    entries.extend(history(registry));
    entries.truncate(MAX_ENTRIES);
    store(registry, HISTORY, &entries)
}

pub fn baseline(registry: &impl Registry) -> Option<Baseline> {
    load(registry, BASELINE)
}

pub fn set_baseline(registry: &impl Registry, baseline: Option<&Baseline>) -> io::Result<()> {
    match baseline {
        Some(b) => store(registry, BASELINE, b),
        None => registry.delete(&Hive::Machine, HOME, BASELINE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Problem;
    use crate::registry::MemoryRegistry;

    fn outcome(id: &str, changed: bool, problem: Option<Problem>) -> Outcome {
        Outcome {
            id: id.into(),
            changed,
            problem,
            detail: None,
        }
    }

    #[test]
    fn history_keeps_what_happened_newest_first() {
        let r = MemoryRegistry::default();
        let first = [
            outcome("widgets", true, None),
            outcome("recall", false, None),
            outcome("copilot", false, Some(Problem::WriteFailed)),
            outcome("<b>not ours</b>", false, Some(Problem::UnknownSetting)),
        ];
        record(&r, Kind::Apply, &first, 1).unwrap();
        record(&r, Kind::Undo, &[outcome("widgets", true, None)], 2).unwrap();
        let seen: Vec<_> = history(&r)
            .into_iter()
            .map(|e| (e.at, e.id, e.kind, e.ok))
            .collect();
        assert_eq!(
            seen,
            [
                (2, "widgets".to_owned(), Kind::Undo, true),
                (1, "widgets".to_owned(), Kind::Apply, true),
                (1, "copilot".to_owned(), Kind::Apply, false),
            ]
        );
    }

    #[test]
    fn history_does_not_grow_forever() {
        let r = MemoryRegistry::default();
        for at in 0..MAX_ENTRIES as u64 + 20 {
            record(&r, Kind::Apply, &[outcome("widgets", true, None)], at).unwrap();
        }
        let entries = history(&r);
        assert_eq!(entries.len(), MAX_ENTRIES);
        assert_eq!(entries[0].at, MAX_ENTRIES as u64 + 19);
    }

    #[test]
    fn cleaning_is_in_the_history_with_its_size() {
        let r = MemoryRegistry::default();
        // As version 0.1.0 left it.
        let old = r#"[{"at":1,"id":"widgets","kind":"apply","ok":true}]"#;
        r.write(&Hive::Machine, HOME, HISTORY, &RawValue::string(old))
            .unwrap();
        let clean = |id: &str, files| Cleaned {
            id: id.into(),
            size: cleanup::Size { bytes: 5, files },
            kept: 0,
            problem: None,
        };
        let cleaned = [
            clean("clean-user-temp", 2),
            clean("clean-recycle-bin", 0),
            clean("<b>not ours</b>", 1),
        ];
        record_clean(&r, &cleaned, 2).unwrap();
        let seen: Vec<_> = history(&r).into_iter().map(|e| (e.id, e.bytes)).collect();
        let expected = [("clean-user-temp", Some(5)), ("widgets", None)];
        assert_eq!(seen, expected.map(|(id, bytes)| (id.to_owned(), bytes)));
    }

    #[test]
    fn damaged_history_is_just_empty() {
        let r = MemoryRegistry::default();
        r.write(&Hive::Machine, HOME, HISTORY, &RawValue::string("{"))
            .unwrap();
        assert!(history(&r).is_empty());
        assert_eq!(baseline(&r), None);
    }
}
