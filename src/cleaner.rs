use remove_dir_all::remove_dir_all;
use crate::walker::TargetFolder;

/// Result of a cleaning operation
#[derive(Debug)]
pub struct CleanResult {
    pub success_count: usize,
    pub error_count: usize,
    pub total_size_freed: u64,
    pub errors: Vec<(String, String)>,
}

/// Filter out nested target folders (folders that are inside other target folders)
pub fn filter_nested_folders(folders: &[TargetFolder]) -> Vec<&TargetFolder> {
    let mut filtered = Vec::new();
    
    for folder in folders {
        let mut is_nested = false;
        for other in folders {
            if folder.path != other.path && folder.path.starts_with(&other.path) {
                is_nested = true;
                break;
            }
        }
        if !is_nested {
            filtered.push(folder);
        }
    }
    
    filtered
}

/// Clean target folders (delete them)
pub fn clean_folders(
    folders: &[TargetFolder],
    dry_run: bool,
) -> Result<CleanResult, Box<dyn std::error::Error>> {
    // Filter out nested folders to avoid trying to delete folders inside already-deleted parents
    let filtered_folders = filter_nested_folders(folders);
    
    let mut result = CleanResult {
        success_count: 0,
        error_count: 0,
        total_size_freed: 0,
        errors: Vec::new(),
    };

    for folder in filtered_folders {
        if dry_run {
            // In dry-run mode, just count and accumulate size
            result.success_count += 1;
            result.total_size_freed += folder.size;
        } else {
            // Actually delete the folder
            match remove_dir_all(&folder.path) {
                Ok(_) => {
                    result.success_count += 1;
                    result.total_size_freed += folder.size;
                }
                Err(e) => {
                    result.error_count += 1;
                    result.errors.push((
                        folder.path.to_string_lossy().to_string(),
                        e.to_string(),
                    ));
                }
            }
        }
    }

    Ok(result)
}

/// Format bytes into human-readable format
pub fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    const THRESHOLD: f64 = 1024.0;

    if bytes == 0 {
        return "0 B".to_string();
    }

    let bytes_f64 = bytes as f64;
    let exp = (bytes_f64.ln() / THRESHOLD.ln()) as usize;
    let exp = exp.min(UNITS.len() - 1);
    let size = bytes_f64 / THRESHOLD.powi(exp as i32);

    format!("{:.2} {}", size, UNITS[exp])
}