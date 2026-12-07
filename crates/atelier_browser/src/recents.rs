pub mod place;
pub mod sort;
pub mod view;

use crate::recents::place::RecentPlace;
use std::{path::Path, time::SystemTime};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Recents {
    places: Vec<RecentPlace>,
}

impl Recents {
    const KEY: &str = "recents";
    const LIMIT: usize = 256;

    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        storage
            .and_then(|storage| eframe::get_value(storage, Self::KEY))
            .unwrap_or_default()
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, Self::KEY, self);
    }

    pub fn iter(&self) -> impl Iterator<Item = &RecentPlace> {
        self.places.iter()
    }

    pub fn opened(&mut self, path: &Path) {
        let place = match self.places.iter().position(|place| place.path == path) {
            Some(index) => {
                let mut place = self.places.remove(index);
                place.touch();
                place
            }
            None => RecentPlace::new(
                path.to_path_buf(),
                SystemTime::now(),
                RecentPlace::read_size(path),
            ),
        };

        self.places.insert(0, place);
        self.trim();
    }

    pub fn scan(&mut self, root: &Path) {
        for entry in walkdir::WalkDir::new(root)
            .into_iter()
            .filter_map(Result::ok)
        {
            let path = entry.path();
            let is_place = matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("rbxl" | "rbxlx")
            );

            if !is_place || self.contains(path) {
                continue;
            }

            let Ok(metadata) = entry.metadata() else {
                continue;
            };

            self.places.push(RecentPlace::new(
                path.to_path_buf(),
                metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                Some(metadata.len()),
            ));
        }

        self.places.sort_by(|a, b| b.modified.cmp(&a.modified));
        self.trim();
    }

    pub fn contains(&self, path: &Path) -> bool {
        self.places.iter().any(|place| place.path == path)
    }

    pub fn toggle_pin(&mut self, path: &Path) {
        if let Some(place) = self.places.iter_mut().find(|place| place.path == path) {
            place.pinned = !place.pinned;
        }
    }

    pub fn remove(&mut self, path: &Path) {
        self.places.retain(|place| place.path != path);
    }

    pub fn clear(&mut self) {
        self.places.clear();
    }

    pub fn prune_missing(&mut self) {
        self.places.retain(|place| place.path.exists());
    }

    fn trim(&mut self) {
        let mut unpinned = 0;
        self.places.retain(|place| {
            if place.pinned {
                return true;
            }
            unpinned += 1;
            unpinned <= Self::LIMIT
        });
    }
}
