use std::collections::{BTreeMap, BTreeSet};

use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
};
use winreg::HKEY;
use winreg::RegKey;

#[derive(Debug, Clone)]
pub struct RegEntry {
    pub key: String,
    pub values: BTreeMap<String, String>,
}

impl RegEntry {
    pub fn value(&self, names: &[&str]) -> Option<&str> {
        names.iter().find_map(|name| {
            self.values
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        })
    }
}

pub fn read_tree(root: HKEY, path: &str) -> Vec<RegEntry> {
    let mut entries = BTreeMap::new();

    for flags in [KEY_READ | KEY_WOW64_64KEY, KEY_READ | KEY_WOW64_32KEY] {
        let Ok(key) = RegKey::predef(root).open_subkey_with_flags(path, flags) else {
            continue;
        };
        for subkey_name in key.enum_keys().flatten() {
            let Ok(subkey) = key.open_subkey_with_flags(&subkey_name, KEY_READ) else {
                continue;
            };
            let mut values = BTreeMap::new();
            for value_name in subkey.enum_values().flatten().map(|(name, _)| name) {
                if let Ok(value) = subkey.get_value::<String, _>(&value_name) {
                    if !value.trim().is_empty() {
                        values.insert(value_name, value);
                    }
                }
            }
            entries.entry(subkey_name.clone()).or_insert(RegEntry {
                key: subkey_name,
                values,
            });
        }
    }

    entries.into_values().collect()
}

pub fn all_roots() -> [HKEY; 2] {
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
}

pub fn unique_entries(entries: Vec<RegEntry>) -> Vec<RegEntry> {
    let mut seen = BTreeSet::new();
    entries
        .into_iter()
        .filter(|entry| seen.insert(entry.key.to_lowercase()))
        .collect()
}
