use std::path::{Path, PathBuf};
use anyhow::Result;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub path: PathBuf,
    pub size: u64,
    pub is_dir: bool,
    pub created: std::time::SystemTime,
    pub modified: std::time::SystemTime,
}

pub struct SystemScanner;

impl SystemScanner {
    pub fn scan_directory(path: &Path) -> Result<Vec<FileInfo>> {
        let mut files = Vec::new();

        for entry in WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path().to_path_buf();
            let metadata = entry.metadata()?;

            files.push(FileInfo {
                path,
                size: metadata.len(),
                is_dir: metadata.is_dir(),
                created: metadata.created()?,
                modified: metadata.modified()?,
            });
        }

        Ok(files)
    }

    pub fn get_directory_size(path: &Path) -> Result<u64> {
        let mut total_size = 0u64;

        for entry in WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.metadata()?.is_file() {
                total_size += entry.metadata()?.len();
            }
        }

        Ok(total_size)
    }
}
