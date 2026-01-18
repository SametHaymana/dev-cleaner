use std::path::Path;

/// List of folder names that should be cleaned
/// These are common dependency and build folders across different languages
pub const TARGET_FOLDERS: &[&str] = &[
    // Node.js/JavaScript
    "node_modules",
    "dist",
    "build",
    ".next",
    ".nuxt",
    "out",
    // Python
    ".venv",
    "venv",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    // Rust
    "target",
    // Java (Maven/Gradle)
    // Note: "target" is already included for Rust, but works for Java too
    // Go
    "vendor",
    "bin",
];

/// Check if a directory name matches any of the target folders to clean
pub fn is_target_folder(name: &str) -> bool {
    TARGET_FOLDERS.contains(&name)
}

/// Check if a path is a target folder that should be cleaned
pub fn is_target_path(path: &Path) -> bool {
    if let Some(name) = path.file_name() {
        if let Some(name_str) = name.to_str() {
            return is_target_folder(name_str);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_is_target_folder() {
        assert!(is_target_folder("node_modules"));
        assert!(is_target_folder("target"));
        assert!(is_target_folder(".venv"));
        assert!(!is_target_folder("src"));
        assert!(!is_target_folder("main.rs"));
    }

    #[test]
    fn test_is_target_path() {
        assert!(is_target_path(&PathBuf::from("/path/to/node_modules")));
        assert!(is_target_path(&PathBuf::from("/path/to/target")));
        assert!(is_target_path(&PathBuf::from("/path/to/.venv")));
        assert!(!is_target_path(&PathBuf::from("/path/to/src")));
    }
}