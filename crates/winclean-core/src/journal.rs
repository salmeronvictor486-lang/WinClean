//! The history of changes and the measurement taken before the first one.
//! Both are only information: nothing here is ever used to undo.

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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Seconds since 1970.
    pub at: u64,
    pub id: String,
    pub kind: Kind,
    pub ok: bool,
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

fn load<T: DeserializeOwned>(registry: &impl Registry, name: &str) -> Option<T> {
    let raw = registry.read(&Hive::Machine, HOME, name).ok()??;
    serde_json::from_str(&raw.as_string()?).ok()
}

fn store(registry: &impl Registry, name: &str, value: &impl Serialize) -> io::Result<()> {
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
    let mut entries: Vec<Entry> = outcomes
        .iter()
        .filter(|o| o.changed || o.problem.is_some())
        .filter(|o| crate::catalog::find(&o.id).is_some())
        .map(|o| Entry {
            at,
            id: o.id.clone(),
            kind,
            ok: o.changed,
        })
        .collect();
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
    fn damaged_history_is_just_empty() {
        let r = MemoryRegistry::default();
        r.write(&Hive::Machine, HOME, HISTORY, &RawValue::string("{"))
            .unwrap();
        assert!(history(&r).is_empty());
        assert_eq!(baseline(&r), None);
    }
}
