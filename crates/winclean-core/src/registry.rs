//! The few registry operations the engine needs, behind a trait so the engine
//! can be tested without Windows.

use serde::{Deserialize, Serialize};
use std::io;

pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;

/// A value exactly as stored: its type number and its raw bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawValue {
    pub kind: u32,
    pub data: Vec<u8>,
}

impl RawValue {
    pub fn dword(n: u32) -> Self {
        Self {
            kind: REG_DWORD,
            data: n.to_le_bytes().to_vec(),
        }
    }

    pub fn as_dword(&self) -> Option<u32> {
        let bytes: [u8; 4] = self.data.as_slice().try_into().ok()?;
        (self.kind == REG_DWORD).then(|| u32::from_le_bytes(bytes))
    }

    pub fn string(text: &str) -> Self {
        let data = text
            .encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        Self { kind: REG_SZ, data }
    }

    pub fn as_string(&self) -> Option<String> {
        if self.kind != REG_SZ || !self.data.len().is_multiple_of(2) {
            return None;
        }
        let units: Vec<u16> = self
            .data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes(*b))
            .collect();
        let text = String::from_utf16(&units).ok()?;
        Some(text.trim_end_matches('\0').to_owned())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hive {
    Machine,
    /// `HKEY_USERS\<SID>`
    User(String),
}

pub trait Registry {
    /// `Ok(None)` when the value or its key does not exist.
    fn read(&self, hive: &Hive, key: &str, name: &str) -> io::Result<Option<RawValue>>;
    /// Creates the key if needed and makes sure the value reaches the disk.
    fn write(&self, hive: &Hive, key: &str, name: &str, value: &RawValue) -> io::Result<()>;
    /// Succeeds if the value is already gone.
    fn delete(&self, hive: &Hive, key: &str, name: &str) -> io::Result<()>;
    fn key_exists(&self, hive: &Hive, key: &str) -> io::Result<bool>;
    /// Returns `false`, and keeps the key, if it has values or subkeys.
    fn delete_key_if_empty(&self, hive: &Hive, key: &str) -> io::Result<bool>;
}

#[cfg(windows)]
pub use real::WindowsRegistry;

#[cfg(windows)]
mod real {
    use super::{Hive, RawValue, Registry};
    use std::borrow::Cow;
    use std::io;
    use winreg::enums::*;
    use winreg::{RegKey, RegValue};

    pub struct WindowsRegistry;

    fn missing_is_none<T>(result: io::Result<T>) -> io::Result<Option<T>> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn root(hive: &Hive) -> io::Result<RegKey> {
        match hive {
            Hive::Machine => Ok(RegKey::predef(HKEY_LOCAL_MACHINE)),
            // Fails if that user is not signed in, instead of creating a key.
            Hive::User(sid) => RegKey::predef(HKEY_USERS).open_subkey(sid),
        }
    }

    fn open(hive: &Hive, key: &str, access: u32) -> io::Result<Option<RegKey>> {
        missing_is_none(root(hive)?.open_subkey_with_flags(key, access | KEY_WOW64_64KEY))
    }

    fn reg_type(kind: u32) -> io::Result<RegType> {
        Ok(match kind {
            0 => REG_NONE,
            1 => REG_SZ,
            2 => REG_EXPAND_SZ,
            3 => REG_BINARY,
            4 => REG_DWORD,
            5 => REG_DWORD_BIG_ENDIAN,
            6 => REG_LINK,
            7 => REG_MULTI_SZ,
            8 => REG_RESOURCE_LIST,
            9 => REG_FULL_RESOURCE_DESCRIPTOR,
            10 => REG_RESOURCE_REQUIREMENTS_LIST,
            11 => REG_QWORD,
            _ => return Err(io::Error::other("unknown registry type")),
        })
    }

    impl Registry for WindowsRegistry {
        fn read(&self, hive: &Hive, key: &str, name: &str) -> io::Result<Option<RawValue>> {
            let Some(key) = open(hive, key, KEY_READ)? else {
                return Ok(None);
            };
            let value = missing_is_none(key.get_raw_value(name))?;
            Ok(value.map(|v| RawValue {
                kind: v.vtype as u32,
                data: v.bytes.into_owned(),
            }))
        }

        fn write(&self, hive: &Hive, key: &str, name: &str, value: &RawValue) -> io::Result<()> {
            let (key, _) = root(hive)?
                .create_subkey_with_flags(key, KEY_READ | KEY_SET_VALUE | KEY_WOW64_64KEY)?;
            let value = RegValue {
                bytes: Cow::Borrowed(&value.data),
                vtype: reg_type(value.kind)?,
            };
            key.set_raw_value(name, &value)?;
            flush(&key)
        }

        fn delete(&self, hive: &Hive, key: &str, name: &str) -> io::Result<()> {
            let Some(key) = open(hive, key, KEY_READ | KEY_SET_VALUE)? else {
                return Ok(());
            };
            missing_is_none(key.delete_value(name))?;
            flush(&key)
        }

        fn key_exists(&self, hive: &Hive, key: &str) -> io::Result<bool> {
            Ok(open(hive, key, KEY_READ)?.is_some())
        }

        fn delete_key_if_empty(&self, hive: &Hive, key: &str) -> io::Result<bool> {
            let Some(opened) = open(hive, key, KEY_READ)? else {
                return Ok(true);
            };
            let info = opened.query_info()?;
            if info.sub_keys > 0 || info.values > 0 {
                return Ok(false);
            }
            drop(opened);
            root(hive)?.delete_subkey_with_flags(key, KEY_WOW64_64KEY)?;
            Ok(true)
        }
    }

    fn flush(key: &RegKey) -> io::Result<()> {
        use windows::Win32::System::Registry::{RegFlushKey, HKEY};
        // SAFETY: the handle belongs to `key`, which is alive during the call.
        unsafe { RegFlushKey(HKEY(key.raw_handle() as _)) }
            .ok()
            .map_err(io::Error::from)
    }
}

/// Registry kept in memory: for tests and for the simulated preview data.
#[derive(Default)]
pub struct MemoryRegistry {
    keys: std::cell::RefCell<Keys>,
    /// Value names that refuse to be written, to test failures.
    pub read_only: std::cell::RefCell<Vec<String>>,
}

type Keys = std::collections::BTreeMap<(Hive, String), Vec<(String, RawValue)>>;

impl MemoryRegistry {
    /// Everything it holds, to compare before and after.
    pub fn snapshot(&self) -> impl PartialEq + std::fmt::Debug {
        let mut keys = self.keys.borrow().clone();
        for values in keys.values_mut() {
            values.sort_by(|a, b| a.0.cmp(&b.0));
        }
        keys
    }

    fn check(&self, name: &str) -> io::Result<()> {
        if self.read_only.borrow().iter().any(|n| n == name) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }

    pub fn create_key(&self, hive: &Hive, key: &str) {
        let mut keys = self.keys.borrow_mut();
        let key = key.to_lowercase();
        for (end, _) in key.match_indices('\\').chain([(key.len(), "")]) {
            keys.entry((hive.clone(), key[..end].to_owned()))
                .or_default();
        }
    }
}

impl Registry for MemoryRegistry {
    fn read(&self, hive: &Hive, key: &str, name: &str) -> io::Result<Option<RawValue>> {
        let keys = self.keys.borrow();
        Ok(keys
            .get(&(hive.clone(), key.to_lowercase()))
            .and_then(|values| values.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)))
            .map(|(_, v)| v.clone()))
    }

    fn write(&self, hive: &Hive, key: &str, name: &str, value: &RawValue) -> io::Result<()> {
        self.check(name)?;
        self.create_key(hive, key);
        self.delete(hive, key, name)?;
        self.keys
            .borrow_mut()
            .entry((hive.clone(), key.to_lowercase()))
            .or_default()
            .push((name.to_owned(), value.clone()));
        Ok(())
    }

    fn delete(&self, hive: &Hive, key: &str, name: &str) -> io::Result<()> {
        self.check(name)?;
        if let Some(values) = self
            .keys
            .borrow_mut()
            .get_mut(&(hive.clone(), key.to_lowercase()))
        {
            values.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        }
        Ok(())
    }

    fn key_exists(&self, hive: &Hive, key: &str) -> io::Result<bool> {
        Ok(self
            .keys
            .borrow()
            .contains_key(&(hive.clone(), key.to_lowercase())))
    }

    fn delete_key_if_empty(&self, hive: &Hive, key: &str) -> io::Result<bool> {
        let key = key.to_lowercase();
        let mut keys = self.keys.borrow_mut();
        let inside = format!("{key}\\");
        let has_subkeys = keys
            .keys()
            .any(|(h, k)| h == hive && k.starts_with(&inside));
        let id = (hive.clone(), key);
        if has_subkeys || keys.get(&id).is_some_and(|values| !values.is_empty()) {
            return Ok(false);
        }
        keys.remove(&id);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_convert_both_ways() {
        assert_eq!(RawValue::dword(0x0102_0304).as_dword(), Some(0x0102_0304));
        assert_eq!(
            RawValue::string("año {\"a\":1}").as_string().as_deref(),
            Some("año {\"a\":1}")
        );
        assert_eq!(RawValue::string("1").as_dword(), None);
        assert_eq!(RawValue::dword(1).as_string(), None);
    }
}
