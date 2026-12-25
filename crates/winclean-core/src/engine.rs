//! Detects, applies and reverts the settings of the catalog.
//!
//! Applying always goes in this order: read the current values, save them,
//! check that they were saved, and only then write. If a write fails, what was
//! already written goes back.
//!
//! The saved values live in `HKLM\SOFTWARE\WinClean\Backups`, which only
//! administrators can write. Being in the registry, a Windows restore point
//! brings back the settings and this record together.

use crate::catalog::{self, Action, Level, Risk, Scope, Setting, Text, Undo, Value};
use crate::packages::{Packages, Reinstall};
use crate::power::{self, PowerPlans};
use crate::registry::{Hive, RawValue, Registry};
use crate::{Category, Edition};
use serde::{Deserialize, Serialize};
use std::io;

/// WinClean's own key. The history and the measurement are values here.
pub const HOME: &str = r"SOFTWARE\WinClean";
pub const BACKUPS: &str = r"SOFTWARE\WinClean\Backups";
const RECORD_VERSION: u32 = 1;

/// What the engine must know about the PC it runs on.
#[derive(Debug, Clone)]
pub struct Machine {
    pub build: Option<u32>,
    pub edition: Edition,
    /// SID of the person using the session, if it could be identified.
    pub user: Option<String>,
    /// `false` when another account accepted the administrator prompt. Windows
    /// can then only uninstall apps of that other account.
    pub runs_as_user: bool,
}

pub struct Engine<R: Registry, P: Packages, W: PowerPlans> {
    pub registry: R,
    pub packages: P,
    pub power: W,
    pub machine: Machine,
}

/// Can this setting be used here?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Availability {
    Ready,
    WrongWindows,
    NoUser,
    OtherAccount,
    /// This PC does not have that power plan.
    NotOffered,
    Unreadable,
}

/// One setting as the UI shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingView {
    pub id: &'static str,
    pub category: Category,
    pub level: Level,
    pub risk: Risk,
    pub undo: Undo,
    pub name: Text,
    pub about: Text,
    pub loses: Text,
    pub allowed: Text,
    pub blocked: Text,
    pub source: &'static str,
    pub availability: Availability,
    /// `true` when Windows already has the values WinClean would write.
    pub is_blocked: bool,
    /// `true` when WinClean changed it, so it can be undone.
    pub can_undo: bool,
    /// Microsoft documents it for this edition of Windows.
    pub documented_here: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
    UnknownSetting,
    NotAdmin,
    WrongWindows,
    NoUser,
    OtherAccount,
    /// This PC does not have that power plan.
    NotOffered,
    /// The current values could not be read or saved. Nothing was changed.
    BackupFailed,
    /// A write failed and everything is as it was.
    WriteFailed,
    /// A write failed and not everything could go back. The backup is kept.
    Incomplete,
    NothingToUndo,
    /// Undo failed at least in part. The backup is kept to try again.
    UndoFailed,
    /// Not an error: the Store is open so the user can install the app.
    FinishInStore,
    /// Nothing could be cleaned there.
    CleanFailed,
}

#[derive(Debug)]
pub struct Failure {
    pub problem: Problem,
    pub detail: String,
}

fn fail(problem: Problem, detail: impl ToString) -> Failure {
    Failure {
        problem,
        detail: detail.to_string(),
    }
}

/// Result of applying or undoing one setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outcome {
    pub id: String,
    /// `false` and no problem: there was nothing to change.
    pub changed: bool,
    pub problem: Option<Problem>,
    /// Technical detail of the problem, in English.
    pub detail: Option<String>,
}

/// A value as it was before WinClean changed it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Saved {
    name: String,
    /// `None`: it did not exist.
    value: Option<RawValue>,
    /// How many levels of its key did not exist, counting from the end.
    missing_keys: usize,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Record {
    version: u32,
    hive: Hive,
    /// Seconds since 1970.
    applied_at: u64,
    values: Vec<Saved>,
}

/// `A\B\C`, `A\B`, `A`
fn with_parents(key: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(key), |k| k.rfind('\\').map(|end| &k[..end]))
}

impl<R: Registry, P: Packages, W: PowerPlans> Engine<R, P, W> {
    pub fn settings(&self) -> Vec<SettingView> {
        catalog::CATALOG.iter().map(|s| self.view(s)).collect()
    }

    /// Someone installed a removed app again: there is nothing left to undo, and
    /// the uninstaller must not warn about it.
    pub fn forget_returned_apps(&self) {
        for s in catalog::CATALOG {
            let (Action::App(family), Ok(hive)) = (s.action, self.hive(s)) else {
                continue;
            };
            if matches!(self.load(s, &hive), Ok(Some(_)))
                && matches!(self.packages.is_installed(family), Ok(true))
            {
                let _ = self.forget(s, &hive);
            }
        }
    }

    /// Is everything already as WinClean would leave it?
    fn is_done(&self, s: &Setting, hive: &Hive) -> io::Result<bool> {
        match s.action {
            Action::Registry(_) => Ok(all_blocked(s, &self.read_all(s, hive)?)),
            Action::App(family) => Ok(!self.packages.is_installed(family)?),
            Action::PowerPlan(plan) => Ok(self.power.active()? == plan),
        }
    }

    /// Does this PC have what the setting needs?
    fn is_offered(&self, s: &Setting) -> io::Result<bool> {
        match s.action {
            Action::PowerPlan(plan) => self.power.exists(plan),
            _ => Ok(true),
        }
    }

    fn view(&self, s: &'static Setting) -> SettingView {
        let mut is_blocked = false;
        let mut can_undo = false;
        let availability = match self.hive(s) {
            Err(Problem::NoUser) => Availability::NoUser,
            Err(Problem::OtherAccount) => Availability::OtherAccount,
            Err(_) => Availability::WrongWindows,
            Ok(hive) => match (
                self.is_offered(s),
                self.is_done(s, &hive),
                self.load(s, &hive),
            ) {
                (Ok(false), _, Ok(None)) => Availability::NotOffered,
                (Ok(_), Ok(done), Ok(record)) => {
                    is_blocked = done;
                    // An app that is back needs no undo, whoever installed it.
                    let is_app = matches!(s.action, Action::App(_));
                    can_undo = record.is_some() && (done || !is_app);
                    Availability::Ready
                }
                _ => Availability::Unreadable,
            },
        };
        SettingView {
            id: s.id,
            category: s.category,
            level: s.level,
            risk: s.risk,
            undo: s.undo,
            name: s.name,
            about: s.about,
            loses: s.loses,
            allowed: s.allowed,
            blocked: s.blocked,
            source: s.source,
            availability,
            is_blocked,
            can_undo,
            documented_here: s.any_edition || self.machine.edition == Edition::ProOrHigher,
        }
    }

    pub fn apply(&self, ids: &[String]) -> Vec<Outcome> {
        ids.iter()
            .map(|id| outcome(id, self.apply_one(id)))
            .collect()
    }

    /// Undoes in reverse order, so keys shared by several settings end up as
    /// they were.
    pub fn undo(&self, ids: &[String]) -> Vec<Outcome> {
        ids.iter()
            .rev()
            .map(|id| outcome(id, self.undo_one(id).map(|()| true)))
            .collect()
    }

    fn apply_one(&self, id: &str) -> Result<bool, Failure> {
        let s = find(id)?;
        let hive = self.hive(s).map_err(|p| fail(p, "not available here"))?;
        let offered = self.is_offered(s);
        if !offered.map_err(|e| fail(Problem::BackupFailed, e))? {
            return Err(fail(Problem::NotOffered, "not on this PC"));
        }
        let done = self.is_done(s, &hive);
        if done.map_err(|e| fail(Problem::BackupFailed, e))? {
            return Ok(false);
        }
        let before = self
            .read_all(s, &hive)
            .map_err(|e| fail(Problem::BackupFailed, e))?;

        // If WinClean already changed this setting once, the oldest backup is
        // the one that matters: keep it.
        let earlier = self
            .load(s, &hive)
            .map_err(|e| fail(Problem::BackupFailed, e))?;
        if earlier.is_none() {
            self.save(s, &hive, &before).map_err(|e| {
                let _ = self.forget(s, &hive);
                fail(Problem::BackupFailed, e)
            })?;
        }

        let result = match s.action {
            Action::Registry(_) => self.write_all(s, &hive, &before),
            Action::App(family) => self.packages.remove(family),
            Action::PowerPlan(plan) => self.power.activate(plan),
        };
        let Err(error) = result else {
            return Ok(true);
        };
        self.restore_all(s, &hive, &before).map_err(|undo_error| {
            fail(
                Problem::Incomplete,
                format!("{error}; and going back: {undo_error}"),
            )
        })?;
        if earlier.is_none() {
            // Harmless if it stays: undoing would write what is already there.
            let _ = self.forget(s, &hive);
        }
        Err(fail(Problem::WriteFailed, error))
    }

    fn undo_one(&self, id: &str) -> Result<(), Failure> {
        let s = find(id)?;
        let hive = self.hive(s).map_err(|p| fail(p, "not available here"))?;
        let record = self
            .load(s, &hive)
            .map_err(|e| fail(Problem::UndoFailed, e))?
            .ok_or_else(|| fail(Problem::NothingToUndo, "no saved values"))?;
        if let Action::App(family) = s.action {
            let result = self.packages.reinstall(family);
            if result.map_err(|e| fail(Problem::UndoFailed, e))? == Reinstall::StoreOpened {
                return Err(fail(Problem::FinishInStore, "the Store was opened"));
            }
        }
        self.restore_all(s, &hive, &record.values)
            .and_then(|()| self.forget(s, &hive))
            .map_err(|e| fail(Problem::UndoFailed, e))
    }

    /// The registry hive to use, or why the setting is not available.
    fn hive(&self, s: &Setting) -> Result<Hive, Problem> {
        if self.machine.build.is_none_or(|build| build < s.min_build) {
            return Err(Problem::WrongWindows);
        }
        match s.scope {
            Scope::Machine => Ok(Hive::Machine),
            Scope::User => match &self.machine.user {
                Some(_) if matches!(s.action, Action::App(_)) && !self.machine.runs_as_user => {
                    Err(Problem::OtherAccount)
                }
                Some(sid) => Ok(Hive::User(sid.clone())),
                None => Err(Problem::NoUser),
            },
        }
    }

    fn read_all(&self, s: &Setting, hive: &Hive) -> io::Result<Vec<Saved>> {
        if let Action::PowerPlan(_) = s.action {
            return Ok(vec![Saved {
                name: power::SAVED_AS.to_owned(),
                value: Some(RawValue::string(&self.power.active()?)),
                missing_keys: 0,
            }]);
        }
        s.values()
            .iter()
            .map(|v| {
                let mut missing_keys = 0;
                for key in with_parents(v.key) {
                    if self.registry.key_exists(hive, key)? {
                        break;
                    }
                    missing_keys += 1;
                }
                Ok(Saved {
                    name: v.name.to_owned(),
                    value: self.registry.read(hive, v.key, v.name)?,
                    missing_keys,
                })
            })
            .collect()
    }

    fn write_all(&self, s: &Setting, hive: &Hive, before: &[Saved]) -> io::Result<()> {
        for (v, old) in s.values().iter().zip(before) {
            if is_blocked(v, old) {
                continue;
            }
            let new = RawValue::dword(v.blocked);
            self.registry.write(hive, v.key, v.name, &new)?;
            self.expect(hive, v, Some(&new))?;
        }
        Ok(())
    }

    /// Puts every value back, even if one of them fails.
    fn restore_all(&self, s: &Setting, hive: &Hive, saved: &[Saved]) -> io::Result<()> {
        if let Action::PowerPlan(_) = s.action {
            return self.restore_plan(saved);
        }
        let mut result = Ok(());
        for (v, old) in s.values().iter().zip(saved).rev() {
            result = result.and(self.restore_one(hive, v, old));
        }
        result
    }

    fn restore_plan(&self, saved: &[Saved]) -> io::Result<()> {
        let plan = saved_plan(saved).ok_or_else(|| io::Error::other("no saved plan"))?;
        if self.power.active()? == plan {
            return Ok(());
        }
        // The user may have deleted their old plan since. "Balanced" is the one
        // every Windows has.
        if self.power.exists(&plan)? {
            self.power.activate(&plan)
        } else {
            self.power.activate(catalog::BALANCED)
        }
    }

    fn restore_one(&self, hive: &Hive, v: &Value, old: &Saved) -> io::Result<()> {
        if self.registry.read(hive, v.key, v.name)? != old.value {
            match &old.value {
                Some(value) => self.registry.write(hive, v.key, v.name, value)?,
                None => self.registry.delete(hive, v.key, v.name)?,
            }
            self.expect(hive, v, old.value.as_ref())?;
        }
        for key in with_parents(v.key).take(old.missing_keys) {
            if !self.registry.delete_key_if_empty(hive, key)? {
                break;
            }
        }
        Ok(())
    }

    /// Reads a value back to be sure that Windows really stored it.
    fn expect(&self, hive: &Hive, v: &Value, expected: Option<&RawValue>) -> io::Result<()> {
        if self.registry.read(hive, v.key, v.name)?.as_ref() == expected {
            return Ok(());
        }
        Err(io::Error::other(format!("{} did not change", v.name)))
    }

    fn load(&self, s: &Setting, hive: &Hive) -> io::Result<Option<Record>> {
        let name = record_name(s, hive);
        let Some(raw) = self.registry.read(&Hive::Machine, BACKUPS, &name)? else {
            return Ok(None);
        };
        let damaged = || io::Error::other("the saved values are damaged");
        let record: Record =
            serde_json::from_str(&raw.as_string().ok_or_else(damaged)?).map_err(|_| damaged())?;
        // Never write anything that is not exactly this setting.
        let same_values = match s.action {
            Action::PowerPlan(_) => {
                record.values.len() == 1 && saved_plan(&record.values).is_some()
            }
            _ => {
                record.values.len() == s.values().len()
                    && record
                        .values
                        .iter()
                        .zip(s.values())
                        .all(|(old, v)| old.name == v.name)
            }
        };
        if record.version != RECORD_VERSION || record.hive != *hive || !same_values {
            return Err(damaged());
        }
        Ok(Some(record))
    }

    fn save(&self, s: &Setting, hive: &Hive, values: &[Saved]) -> io::Result<()> {
        let record = Record {
            version: RECORD_VERSION,
            hive: hive.clone(),
            applied_at: crate::journal::now(),
            values: values.to_vec(),
        };
        let raw = RawValue::string(&serde_json::to_string(&record)?);
        self.registry
            .write(&Hive::Machine, BACKUPS, &record_name(s, hive), &raw)?;
        if self.load(s, hive)?.as_ref() != Some(&record) {
            return Err(io::Error::other("the saved values could not be read back"));
        }
        Ok(())
    }

    fn forget(&self, s: &Setting, hive: &Hive) -> io::Result<()> {
        self.registry
            .delete(&Hive::Machine, BACKUPS, &record_name(s, hive))?;
        for key in with_parents(BACKUPS).take(2) {
            if !self.registry.delete_key_if_empty(&Hive::Machine, key)? {
                break;
            }
        }
        Ok(())
    }
}

fn record_name(s: &Setting, hive: &Hive) -> String {
    match hive {
        Hive::Machine => s.id.to_owned(),
        Hive::User(sid) => format!("{}@{sid}", s.id),
    }
}

fn find(id: &str) -> Result<&'static Setting, Failure> {
    catalog::find(id).ok_or_else(|| fail(Problem::UnknownSetting, "not in the catalog"))
}

/// The saved power plan, only if it really looks like one.
fn saved_plan(saved: &[Saved]) -> Option<String> {
    saved
        .first()
        .filter(|old| old.name == power::SAVED_AS)
        .and_then(|old| old.value.as_ref()?.as_string())
        .filter(|plan| power::is_guid(plan))
}

fn is_blocked(v: &Value, now: &Saved) -> bool {
    now.value
        .as_ref()
        .and_then(RawValue::as_dword)
        .is_some_and(|n| v.accepts.contains(&n))
}

fn all_blocked(s: &Setting, now: &[Saved]) -> bool {
    s.values().iter().zip(now).all(|(v, n)| is_blocked(v, n))
}

fn outcome(id: &str, result: Result<bool, Failure>) -> Outcome {
    let (changed, problem, detail) = match result {
        Ok(changed) => (changed, None, None),
        Err(f) => (false, Some(f.problem), Some(f.detail)),
    };
    Outcome {
        id: id.to_owned(),
        changed,
        problem,
        detail,
    }
}

/// The same problem for every requested setting.
pub(crate) fn refuse(ids: &[String], problem: Problem) -> Vec<Outcome> {
    ids.iter()
        .map(|id| outcome(id, Err(fail(problem, "refused before starting"))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::CATALOG;
    use crate::packages::MemoryPackages;
    use crate::power::MemoryPowerPlans;
    use crate::registry::MemoryRegistry;

    const SID: &str = "S-1-5-21-1-2-3-1001";
    const M: Hive = Hive::Machine;
    const DATA: &str = r"SOFTWARE\Policies\Microsoft\Windows\DataCollection";

    type TestEngine = Engine<MemoryRegistry, MemoryPackages, MemoryPowerPlans>;

    fn engine() -> TestEngine {
        let registry = MemoryRegistry::default();
        registry.create_key(&M, r"SOFTWARE\Policies\Microsoft\Windows");
        registry.create_key(&M, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies");
        registry.create_key(&Hive::User(SID.into()), r"Software\Policies");
        Engine {
            registry,
            packages: MemoryPackages::with_everything_installed(),
            power: MemoryPowerPlans::default(),
            machine: Machine {
                build: Some(26100),
                edition: Edition::ProOrHigher,
                user: Some(SID.into()),
                runs_as_user: true,
            },
        }
    }

    fn all() -> Vec<String> {
        CATALOG.iter().map(|s| s.id.to_owned()).collect()
    }

    fn ids(id: &str) -> Vec<String> {
        vec![id.to_owned()]
    }

    fn view(e: &TestEngine, id: &str) -> SettingView {
        e.settings().into_iter().find(|s| s.id == id).unwrap()
    }

    #[test]
    fn everything_applies_and_undo_leaves_no_trace() {
        let e = engine();
        // Odd but possible starting points: another type, another value.
        let odd = RawValue::string("hello");
        e.registry
            .write(&M, DATA, "DoNotShowFeedbackNotifications", &odd)
            .unwrap();
        e.registry
            .write(&M, DATA, "AllowTelemetry", &RawValue::dword(3))
            .unwrap();
        let before = e.registry.snapshot();

        for o in e.apply(&all()) {
            assert!(o.changed && o.problem.is_none(), "{o:?}");
        }
        assert!(e.settings().iter().all(|s| s.is_blocked && s.can_undo));

        for o in e.undo(&all()) {
            assert!(o.changed && o.problem.is_none(), "{o:?}");
        }
        assert_eq!(e.registry.snapshot(), before);
        assert_eq!(e.power.active().unwrap(), catalog::BALANCED);
    }

    #[test]
    fn undoing_one_leaves_the_others() {
        let e = engine();
        e.apply(&all());
        e.undo(&ids("optional-diagnostic-data"));
        for s in e.settings() {
            assert_eq!(s.is_blocked, s.id != "optional-diagnostic-data", "{}", s.id);
        }
    }

    #[test]
    fn stricter_values_are_left_alone() {
        let e = engine();
        e.registry
            .write(&M, DATA, "AllowTelemetry", &RawValue::dword(0))
            .unwrap();
        let before = e.registry.snapshot();
        assert!(view(&e, "optional-diagnostic-data").is_blocked);
        let o = &e.apply(&ids("optional-diagnostic-data"))[0];
        assert!(!o.changed && o.problem.is_none());
        assert_eq!(e.registry.snapshot(), before);
    }

    #[test]
    fn nothing_changes_if_the_backup_cannot_be_saved() {
        let e = engine();
        e.registry.read_only.borrow_mut().push("widgets".into());
        let o = &e.apply(&ids("widgets"))[0];
        assert_eq!(o.problem, Some(Problem::BackupFailed));
        assert!(!view(&e, "widgets").is_blocked);
    }

    #[test]
    fn a_failed_write_puts_the_earlier_ones_back() {
        let e = engine();
        e.registry
            .read_only
            .borrow_mut()
            .push("UploadUserActivities".into());
        let before = e.registry.snapshot();
        let o = &e.apply(&ids("activity-history"))[0];
        assert_eq!(o.problem, Some(Problem::WriteFailed));
        assert_eq!(e.registry.snapshot(), before);
    }

    #[test]
    fn applying_again_keeps_the_oldest_backup() {
        let e = engine();
        let before = e.registry.snapshot();
        let paint = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint";
        e.apply(&ids("paint-ai"));
        // Something else changes one value and the user applies again.
        e.registry
            .write(&M, paint, "DisableCocreator", &RawValue::dword(0))
            .unwrap();
        assert!(e.apply(&ids("paint-ai"))[0].changed);
        e.undo(&ids("paint-ai"));
        assert_eq!(e.registry.snapshot(), before);
    }

    #[test]
    fn a_failed_undo_keeps_the_backup() {
        let e = engine();
        e.apply(&ids("widgets"));
        e.registry
            .read_only
            .borrow_mut()
            .push("AllowNewsAndInterests".into());
        assert_eq!(
            e.undo(&ids("widgets"))[0].problem,
            Some(Problem::UndoFailed)
        );
        assert!(view(&e, "widgets").can_undo);
        e.registry.read_only.borrow_mut().clear();
        assert!(e.undo(&ids("widgets"))[0].problem.is_none());
    }

    #[test]
    fn a_damaged_or_foreign_backup_is_never_written() {
        for text in [
            "not json",
            r#"{"version":1,"hive":"machine","applied_at":0,"values":[]}"#,
            r#"{"version":1,"hive":"machine","applied_at":0,"values":[{"name":"EnableLUA","value":null,"missing_keys":0}]}"#,
            r#"{"version":2,"hive":"machine","applied_at":0,"values":[{"name":"AllowNewsAndInterests","value":null,"missing_keys":0}]}"#,
            r#"{"version":1,"hive":{"user":"S-1-5-18"},"applied_at":0,"values":[{"name":"AllowNewsAndInterests","value":null,"missing_keys":0}]}"#,
        ] {
            let e = engine();
            e.registry
                .write(&M, BACKUPS, "widgets", &RawValue::string(text))
                .unwrap();
            let before = e.registry.snapshot();
            assert_eq!(view(&e, "widgets").availability, Availability::Unreadable);
            assert_eq!(
                e.undo(&ids("widgets"))[0].problem,
                Some(Problem::UndoFailed)
            );
            assert_eq!(
                e.apply(&ids("widgets"))[0].problem,
                Some(Problem::BackupFailed)
            );
            assert_eq!(e.registry.snapshot(), before, "{text}");
        }
    }

    #[test]
    fn unknown_ids_are_refused() {
        let e = engine();
        let before = e.registry.snapshot();
        for id in ["", "nope", r"SOFTWARE\Policies", "Widgets"] {
            assert_eq!(e.apply(&ids(id))[0].problem, Some(Problem::UnknownSetting));
            assert_eq!(e.undo(&ids(id))[0].problem, Some(Problem::UnknownSetting));
        }
        assert_eq!(e.registry.snapshot(), before);
    }

    #[test]
    fn user_settings_need_a_known_user_and_never_use_another_hive() {
        let mut e = engine();
        e.machine.user = None;
        assert_eq!(
            view(&e, "tailored-experiences").availability,
            Availability::NoUser
        );
        assert_eq!(
            e.apply(&ids("tailored-experiences"))[0].problem,
            Some(Problem::NoUser)
        );
        // Machine settings still work.
        assert!(e.apply(&ids("widgets"))[0].changed);
    }

    #[test]
    fn each_user_has_their_own_backup() {
        let mut e = engine();
        e.apply(&ids("tailored-experiences"));
        e.machine.user = Some("S-1-5-21-1-2-3-1002".into());
        let other = view(&e, "tailored-experiences");
        assert!(!other.is_blocked && !other.can_undo);
        assert_eq!(
            e.undo(&ids("tailored-experiences"))[0].problem,
            Some(Problem::NothingToUndo)
        );
    }

    #[test]
    fn old_windows_only_gets_what_it_supports() {
        let mut e = engine();
        e.machine.build = Some(19045);
        for s in e.settings() {
            let only_11 = catalog::find(s.id).unwrap().min_build > 19045;
            assert_eq!(s.availability == Availability::WrongWindows, only_11);
        }
        assert_eq!(
            e.apply(&ids("widgets"))[0].problem,
            Some(Problem::WrongWindows)
        );
        e.machine.build = None;
        assert!(e
            .apply(&all())
            .iter()
            .all(|o| o.problem == Some(Problem::WrongWindows)));
    }

    #[test]
    fn apps_go_and_come_back() {
        let e = engine();
        let before = e.registry.snapshot();
        assert!(e.apply(&ids("app-weather"))[0].changed);
        assert!(view(&e, "app-weather").is_blocked && view(&e, "app-weather").can_undo);
        assert!(!view(&e, "app-solitaire").is_blocked);
        assert!(e.undo(&ids("app-weather"))[0].changed);
        assert!(!view(&e, "app-weather").is_blocked);
        assert_eq!(e.registry.snapshot(), before);
    }

    #[test]
    fn an_app_that_only_the_store_can_bring_back_is_not_forgotten() {
        let mut e = engine();
        e.packages.only_from_store = true;
        let before = e.registry.snapshot();
        e.apply(&ids("copilot"));
        let o = &e.undo(&ids("copilot"))[0];
        assert_eq!(o.problem, Some(Problem::FinishInStore));
        assert!(view(&e, "copilot").can_undo);
        // The user installs it from the Store.
        e.packages
            .installed
            .borrow_mut()
            .push("Microsoft.Copilot_8wekyb3d8bbwe");
        assert!(!view(&e, "copilot").can_undo);
        e.forget_returned_apps();
        assert_eq!(e.registry.snapshot(), before);
        assert!(e.apply(&ids("copilot"))[0].changed);
    }

    #[test]
    fn an_app_that_cannot_be_removed_leaves_no_trace() {
        let mut e = engine();
        e.packages.fails = true;
        let before = e.registry.snapshot();
        let o = &e.apply(&ids("copilot"))[0];
        assert_eq!(o.problem, Some(Problem::WriteFailed));
        assert_eq!(e.registry.snapshot(), before);
    }

    #[test]
    fn apps_of_another_account_are_never_removed() {
        let mut e = engine();
        e.machine.runs_as_user = false;
        assert_eq!(
            e.apply(&ids("copilot"))[0].problem,
            Some(Problem::OtherAccount)
        );
        assert_eq!(view(&e, "copilot").availability, Availability::OtherAccount);
        assert!(e.apply(&ids("tailored-experiences"))[0].changed);
    }

    #[test]
    fn the_exact_previous_power_plan_comes_back() {
        const MINE: &str = "11111111-2222-3333-4444-555555555555";
        let mut e = engine();
        e.power.plans.push(MINE);
        e.power.activate(MINE).unwrap();
        let before = e.registry.snapshot();
        assert!(e.apply(&ids("high-performance"))[0].changed);
        assert!(view(&e, "high-performance").is_blocked);
        // Applying twice does not save our own plan as the previous one.
        assert!(!e.apply(&ids("high-performance"))[0].changed);
        assert!(e.undo(&ids("high-performance"))[0].changed);
        assert_eq!(e.power.active().unwrap(), MINE);
        assert_eq!(e.registry.snapshot(), before);

        // The user deletes that plan in between.
        e.apply(&ids("high-performance"));
        e.power.plans.retain(|p| *p != MINE);
        assert!(e.undo(&ids("high-performance"))[0].changed);
        assert_eq!(e.power.active().unwrap(), catalog::BALANCED);
    }

    #[test]
    fn a_pc_without_the_plan_cannot_use_it() {
        let mut e = engine();
        e.power.plans = vec![catalog::BALANCED];
        let before = e.registry.snapshot();
        assert_eq!(
            view(&e, "high-performance").availability,
            Availability::NotOffered
        );
        assert_eq!(
            e.apply(&ids("high-performance"))[0].problem,
            Some(Problem::NotOffered)
        );
        assert_eq!(e.registry.snapshot(), before);
    }

    #[test]
    fn a_plan_that_does_not_change_leaves_no_trace() {
        let mut e = engine();
        e.power.fails = true;
        let before = e.registry.snapshot();
        assert_eq!(
            e.apply(&ids("high-performance"))[0].problem,
            Some(Problem::WriteFailed)
        );
        assert_eq!(e.registry.snapshot(), before);
    }

    #[test]
    fn only_a_real_plan_is_ever_restored() {
        for value in ["cmd /c calc", "{381b4222-f694-41f0-9685-ff5bb260df2e}"] {
            let e = engine();
            e.apply(&ids("high-performance"));
            let raw = e.registry.read(&M, BACKUPS, "high-performance").unwrap();
            let mut record: Record =
                serde_json::from_str(&raw.unwrap().as_string().unwrap()).unwrap();
            record.values[0].value = Some(RawValue::string(value));
            let text = serde_json::to_string(&record).unwrap();
            e.registry
                .write(&M, BACKUPS, "high-performance", &RawValue::string(&text))
                .unwrap();
            assert_eq!(
                e.undo(&ids("high-performance"))[0].problem,
                Some(Problem::UndoFailed)
            );
            assert_eq!(e.power.active().unwrap(), catalog::HIGH_PERFORMANCE);
        }
    }

    #[test]
    fn home_only_confirms_what_microsoft_documents_for_it() {
        let mut e = engine();
        e.machine.edition = Edition::Home;
        assert!(!view(&e, "widgets").documented_here);
        assert!(view(&e, "edge-startup").documented_here);
    }
}
