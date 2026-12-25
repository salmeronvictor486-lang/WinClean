use serde::{Deserialize, Serialize};

/// The six groups shown in the side menu. The serialized id is what the
/// catalog and the frontend use (`"privacy"`, `"ai"`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Privacy,
    Ai,
    PreinstalledApps,
    StartupServices,
    Performance,
    Gaming,
}

impl Category {
    /// Display order in the UI.
    pub const ALL: [Category; 6] = [
        Category::Privacy,
        Category::Ai,
        Category::PreinstalledApps,
        Category::StartupServices,
        Category::Performance,
        Category::Gaming,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_stable_kebab_case() {
        let ids: Vec<String> = Category::ALL
            .iter()
            .map(|c| {
                serde_json::to_value(c)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect();
        assert_eq!(
            ids,
            [
                "privacy",
                "ai",
                "preinstalled-apps",
                "startup-services",
                "performance",
                "gaming"
            ]
        );
    }

    #[test]
    fn ids_round_trip() {
        for c in Category::ALL {
            let json = serde_json::to_string(&c).unwrap();
            assert_eq!(serde_json::from_str::<Category>(&json).unwrap(), c);
        }
    }
}
