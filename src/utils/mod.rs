use humansize::{format_size, BINARY};

pub fn format_bytes(bytes: u64) -> String {
    format_size(bytes, BINARY)
}

pub fn is_safe_to_delete(path: &std::path::Path) -> bool {
    if let Some(parent) = path.parent() {
        let parent_str = parent.to_string_lossy().to_lowercase();
        
        // Safety checks to prevent accidental deletion of system files
        let dangerous_paths = vec![
            "windows",
            "program files",
            "system32",
            "system volume information",
            "recovery",
            "boot",
        ];

        !dangerous_paths.iter().any(|p| parent_str.contains(p))
    } else {
        false
    }
}

pub fn get_temp_dir() -> anyhow::Result<std::path::PathBuf> {
    let username = std::env::var("USERNAME")?;
    Ok(std::path::PathBuf::from(format!(
        "C:\\Users\\{}\\AppData\\Local\\Temp",
        username
    )))
}

pub fn get_windows_dir() -> anyhow::Result<std::path::PathBuf> {
    Ok(std::path::PathBuf::from("C:\\Windows"))
}

pub fn get_appdata_dir() -> anyhow::Result<std::path::PathBuf> {
    let username = std::env::var("USERNAME")?;
    Ok(std::path::PathBuf::from(format!(
        "C:\\Users\\{}\\AppData",
        username
    )))
}
