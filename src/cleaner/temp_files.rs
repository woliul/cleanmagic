use std::path::PathBuf;
use anyhow::Result;
use walkdir::WalkDir;
use crate::cleaner::{Cleaner, CleanerStats};
use crate::utils;
use log::info;

pub struct TempFileCleaner;

impl TempFileCleaner {
    pub fn new() -> Self {
        Self
    }

    fn get_temp_paths() -> Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        
        let username = std::env::var("USERNAME")?;
        let base_paths = vec![
            format!("C:\\Users\\{}\\AppData\\Local\\Temp", username),
            format!("C:\\Windows\\Temp"),
            format!("C:\\Users\\{}\\AppData\\Local\\Microsoft\\Windows\\INetCache", username),
            format!("C:\\Users\\{}\\AppData\\Local\\Microsoft\\Windows\\Temporary Internet Files", username),
        ];

        for path in base_paths {
            if PathBuf::from(&path).exists() {
                paths.push(PathBuf::from(path));
            }
        }

        Ok(paths)
    }

    pub fn scan_temp_files() -> Result<CleanerStats> {
        let mut stats = CleanerStats {
            items_found: 0,
            space_to_free: 0,
            items_removed: 0,
            space_freed: 0,
        };

        for path in Self::get_temp_paths()? {
            for entry in WalkDir::new(&path)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                if let Ok(metadata) = entry.metadata() {
                    if metadata.is_file() {
                        stats.items_found += 1;
                        stats.space_to_free += metadata.len();
                    }
                }
            }
        }

        info!("Temp files scan: {} items, {} bytes", stats.items_found, stats.space_to_free);
        Ok(stats)
    }

    pub fn clean_temp_files() -> Result<CleanerStats> {
        let mut stats = CleanerStats {
            items_found: 0,
            space_to_free: 0,
            items_removed: 0,
            space_freed: 0,
        };

        for path in Self::get_temp_paths()? {
            if path.exists() {
                for entry in WalkDir::new(&path)
                    .into_iter()
                    .filter_map(|e| e.ok())
                {
                    if let Ok(metadata) = entry.metadata() {
                        if metadata.is_file() {
                            stats.items_found += 1;
                            stats.space_to_free += metadata.len();

                            if utils::is_safe_to_delete(entry.path()) {
                                match std::fs::remove_file(entry.path()) {
                                    Ok(_) => {
                                        stats.items_removed += 1;
                                        stats.space_freed += metadata.len();
                                    }
                                    Err(e) => {
                                        log::warn!("Failed to delete {}: {}", entry.path().display(), e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        info!("Temp files cleaned: {} items removed, {} bytes freed", stats.items_removed, stats.space_freed);
        Ok(stats)
    }
}

impl Cleaner for TempFileCleaner {
    fn scan(&self) -> Result<CleanerStats> {
        Self::scan_temp_files()
    }

    fn clean(&self) -> Result<CleanerStats> {
        Self::clean_temp_files()
    }

    fn get_name(&self) -> String {
        "Temporary Files".to_string()
    }
}
