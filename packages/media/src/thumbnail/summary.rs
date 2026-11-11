use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::thumbnail::bundle;

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectorySummary {
    name: String,
    file_count: usize,
    total_size: u64,
}

impl DirectorySummary {
    pub fn from_directory(dir: &Path) -> Vec<Self> {
        let mut summaries = Vec::new();

        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && Self::has_bundle(&path) {
                    summaries.push(Self::summarize_directory(&path));
                }
            }
        }

        summaries
    }

    fn has_bundle(dir: &Path) -> bool {
        dir.join("bundles.json").exists()
    }

    fn summarize_directory(dir: &Path) -> Self {
        let bundle = dir.join("bundles.json");
        let thumbnails = bundle::ImageBundle::read_bundle_file(&bundle);
        let file_count = thumbnails.len();
        let total_size = thumbnails.iter().map(|t| t.file_size as u64).sum();

        Self {
            name: dir.file_name().unwrap().to_str().unwrap().to_owned(),
            file_count,
            total_size,
        }
    }
}