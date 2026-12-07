use std::{path::PathBuf, time::SystemTime};

#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct RecentPlace {
    pub path: PathBuf,
    pub name: String,
    pub modified: SystemTime,
    pub pinned: bool,
    pub thumbnail: Option<PathBuf>,
    #[serde(default)]
    pub size: Option<u64>,
}

impl RecentPlace {
    pub fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || self.name.to_lowercase().contains(query)
            || self.path.to_string_lossy().to_lowercase().contains(query)
    }

    pub fn read_size(path: &std::path::Path) -> Option<u64> {
        std::fs::metadata(path)
            .ok()
            .filter(|m| m.is_file())
            .map(|m| m.len())
    }
}
