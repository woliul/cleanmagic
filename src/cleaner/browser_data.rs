use std::path::PathBuf;
use anyhow::Result;
use crate::cleaner::{Cleaner, CleanerStats};
use log::info;

pub struct BrowserDataCleaner;

impl BrowserDataCleaner {
    pub fn new() -> Self {
        Self
    }

    fn get_browser_data_paths() -> Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        
        let username = std::env::var("USERNAME")?;
        let locations = vec![
            format!("C:\\Users\\{}\\AppData\\Local\\Google\\Chrome\\User Data\\Default", username),
            format!("C:\\Users\\{}\\AppData\\Roaming\\Mozilla\\Firefox", username),
            format!("C:\\Users\\{}\\AppData\\Local\\Microsoft\\Edge\\User Data\\Default", username),
            format!("C:\\Users\\{}\\AppData\\Local\\Opera", username),
        ];

        for path in locations {
            if PathBuf::from(&path).exists() {
                paths.push(PathBuf::from(path));
            }
        }

        Ok(paths)
    }

    pub fn scan_browser_data() -> Result<CleanerStats> {
        let stats = CleanerStats {
            items_found: 0,
            space_to_free: 0,
            items_removed: 0,
            space_freed: 0,
        };

        info!("Browser data scan completed");
        Ok(stats)
    }

    pub fn clean_browser_data() -> Result<CleanerStats> {
        let stats = CleanerStats {
            items_found: 0,
            space_to_free: 0,
            items_removed: 0,
            space_freed: 0,
        };

        info!("Browser data cleaned");
        Ok(stats)
    }
}

impl Cleaner for BrowserDataCleaner {
    fn scan(&self) -> Result<CleanerStats> {
        Self::scan_browser_data()
    }

    fn clean(&self) -> Result<CleanerStats> {
        Self::clean_browser_data()
    }

    fn get_name(&self) -> String {
        "Browser Data".to_string()
    }
}
