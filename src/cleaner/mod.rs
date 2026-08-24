pub mod temp_files;
pub mod cache_cleaner;
pub mod registry_cleaner;
pub mod uninstall_remnants;
pub mod browser_data;

use anyhow::Result;

#[derive(Debug, Clone)]
pub struct CleanerStats {
    pub items_found: u64,
    pub space_to_free: u64,
    pub items_removed: u64,
    pub space_freed: u64,
}

pub trait Cleaner {
    fn scan(&self) -> Result<CleanerStats>;
    fn clean(&self) -> Result<CleanerStats>;
    fn get_name(&self) -> String;
}
