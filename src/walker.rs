use std::path::{Path, PathBuf};
use walkdir::{WalkDir, DirEntry};
use crate::matcher::is_target_path;

/// Represents a folder that should be cleaned
#[derive(Debug, Clone)]
pub struct TargetFolder {
    pub path: PathBuf,
    pub size: u64,
}

/// Walk a directory tree and find all target folders that should be cleaned
pub fn find_target_folders(root: &Path) -> Result<Vec<TargetFolder>, Box<dyn std::error::Error>> {
    let mut targets = Vec::new();
    let mut visited_paths = std::collections::HashSet::new();

    for entry in WalkDir::new(root)
        .min_depth(1)
        .into_iter()
        .filter_entry(|e| should_traverse(e))
    {
        let entry = entry?;
        let path = entry.path();

        // Skip if we've already processed this path (can happen with symlinks)
        if visited_paths.contains(path) {
            continue;
        }

        // Check if this is a target folder
        if entry.file_type().is_dir() && is_target_path(path) {
            visited_paths.insert(path.to_path_buf());
            
            // Calculate directory size
            let size = calculate_dir_size(path)?;
            
            targets.push(TargetFolder {
                path: path.to_path_buf(),
                size,
            });
        }
    }

    Ok(targets)
}

/// Check if we should traverse into a directory
/// Skip hidden directories that aren't target folders themselves
fn should_traverse(entry: &DirEntry) -> bool {
    let path = entry.path();
    
    // Always traverse if it's a target folder (we want to find it)
    if entry.file_type().is_dir() && is_target_path(path) {
        return true;
    }
    
    // Skip hidden directories that start with . (except target folders like .venv, .next)
    if let Some(name) = path.file_name() {
        if let Some(name_str) = name.to_str() {
            if name_str.starts_with('.') && !is_target_path(path) {
                return false;
            }
        }
    }
    
    true
}

/// Calculate the total size of a directory in bytes
fn calculate_dir_size(path: &Path) -> Result<u64, Box<dyn std::error::Error>> {
    let mut total_size = 0u64;
    
    if path.is_dir() {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let entry_path = entry.path();
            let metadata = entry.metadata()?;
            
            if metadata.is_dir() {
                // Recursively calculate subdirectory size
                total_size += calculate_dir_size(&entry_path)?;
            } else {
                total_size += metadata.len();
            }
        }
    }
    
    Ok(total_size)
}
