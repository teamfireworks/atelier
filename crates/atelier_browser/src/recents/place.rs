use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct RecentPlace {
    pub(crate) path: PathBuf,
    pub(crate) name: String,
    pub(crate) modified: SystemTime,
    pub(crate) pinned: bool,
    pub(crate) thumbnail: Option<PathBuf>,
    #[serde(default)]
    pub(crate) size: Option<u64>,
}

impl RecentPlace {
    const SIZE_UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    const JUST_NOW_SECS: u64 = 60;

    pub fn new(path: PathBuf, modified: SystemTime, size: Option<u64>) -> Self {
        Self {
            name: Self::name_of(&path),
            path,
            modified,
            pinned: false,
            thumbnail: None,
            size,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn pinned(&self) -> bool {
        self.pinned
    }

    pub fn touch(&mut self) {
        self.name = Self::name_of(&self.path);
        self.modified = SystemTime::now();
        self.size = Self::read_size(&self.path);
    }

    pub fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || self.name.to_lowercase().contains(query)
            || self.path.to_string_lossy().to_lowercase().contains(query)
    }

    pub fn read_size(path: &Path) -> Option<u64> {
        std::fs::metadata(path)
            .ok()
            .filter(std::fs::Metadata::is_file)
            .map(|metadata| metadata.len())
    }

    pub fn size_text(&self) -> Option<String> {
        let bytes = self.size?;
        if bytes < 1024 {
            return Some(format!("{bytes} B"));
        }

        let mut size = bytes as f64;
        let mut unit = 0;
        while size >= 1024.0 && unit < Self::SIZE_UNITS.len() - 1 {
            size /= 1024.0;
            unit += 1;
        }
        Some(format!("{size:.1} {}", Self::SIZE_UNITS[unit]))
    }

    pub fn modified_text(&self, time: &timeago::Formatter) -> Option<String> {
        let since = SystemTime::now().duration_since(self.modified).ok()?;
        Some(if since.as_secs() <= Self::JUST_NOW_SECS {
            "Just now".to_owned()
        } else {
            time.convert(since)
        })
    }

    fn name_of(path: &Path) -> String {
        path.file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}
