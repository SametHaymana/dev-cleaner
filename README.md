# Dev Cleaner

A powerful command-line tool written in Rust that helps you free up disk space by removing dependency and build folders from your projects. It recursively searches a directory and safely removes common build artifacts and dependency folders.

## Features

- 🚀 **Multi-language support**: Cleans folders for Node.js, Python, Rust, Java, and Go projects
- 🔍 **Recursive scanning**: Automatically finds all target folders in subdirectories
- 🛡️ **Safety first**: Dry-run mode and confirmation prompts to prevent accidental deletions
- 📊 **Detailed reporting**: Shows folder count, sizes, and what will be deleted
- 🎨 **Beautiful output**: Colorized terminal output with progress indicators
- ⚡ **Fast**: Built with Rust for optimal performance

## Supported Folders

### Node.js/JavaScript
- `node_modules/`
- `dist/`
- `build/`
- `.next/` (Next.js)
- `.nuxt/` (Nuxt.js)
- `out/` (Next.js output)

### Python
- `.venv/`
- `venv/`
- `__pycache__/`
- `.pytest_cache/`
- `.mypy_cache/`

### Rust
- `target/` (Cargo build artifacts)

### Java
- `target/` (Maven/Gradle)

### Go
- `vendor/`
- `bin/`

## Installation

### From Source

```bash
git clone <repository-url>
cd dev-cleaner
cargo build --release
```

The binary will be available at `target/release/dev-cleaner`.

### Using Cargo Install (if published)

```bash
cargo install dev-cleaner
```

## Usage

### Basic Usage

```bash
# Preview what would be deleted (dry-run)
./target/release/dev-cleaner ./Desktop --dry-run

# Clean with confirmation prompt
./target/release/dev-cleaner ./Desktop

# Clean without confirmation (use with caution!)
./target/release/dev-cleaner ./Desktop --yes

# Verbose output - show all folders that will be deleted
./target/release/dev-cleaner ./Desktop --verbose
```

### Command-Line Options

```
USAGE:
    dev-cleaner [OPTIONS] <PATH>

ARGS:
    <PATH>    Path to directory to clean

OPTIONS:
    -n, --dry-run    Dry run mode - preview what would be deleted without actually deleting
    -y, --yes        Skip confirmation prompt and proceed with deletion
    -v, --verbose    Verbose output - show all folders that will be deleted
    -h, --help       Print help information
```

## Examples

### Example 1: Preview Before Cleaning

```bash
$ ./target/release/dev-cleaner ~/projects --dry-run

Dev Cleaner
==================================================
ℹ️ Scanning: /Users/user/projects

Found 11740 target folder(s) to clean:
  Total size: 42.94 GB

DRY RUN MODE - No files will be deleted

📁 285 folder(s) to be deleted:

  • /Users/user/projects/project1/node_modules (1.2 GB)
  • /Users/user/projects/project2/target (500 MB)
  • /Users/user/projects/project3/.venv (200 MB)
  ... and 282 more folder(s)

==================================================

📊 Dry Run Summary:
  Would delete 285 folder(s) 
  Would free 37.56 GB
```

### Example 2: Actual Cleanup with Confirmation

```bash
$ ./target/release/dev-cleaner ~/projects

Dev Cleaner
==================================================
ℹ️ Scanning: /Users/user/projects

Found 285 target folder(s) to clean:
  Total size: 37.56 GB

⚠️  WARNING: This will permanently delete the following:
  • 285 folder(s)
  • Total size: 37.56 GB

Do you want to continue? [y/N]: y

Starting cleanup...

⏳ [285/285] Cleaning: /Users/user/projects/project1/node_modules

==================================================

✅ Cleaning Complete!
  Deleted 285 folder(s) successfully

  💾 Cleaned file size: 37.56 GB
```

### Example 3: Verbose Output

```bash
$ ./target/release/dev-cleaner ./my-project --dry-run --verbose

Dev Cleaner
==================================================
ℹ️ Scanning: ./my-project

Found 5 target folder(s) to clean:

  • ./my-project/node_modules (150 MB)
  • ./my-project/.next (50 MB)
  • ./my-project/target (200 MB)
  • ./my-project/.venv (100 MB)
  • ./my-project/dist (25 MB)

DRY RUN MODE - No files will be deleted

📁 5 folder(s) to be deleted:

  • ./my-project/node_modules (150 MB)
  • ./my-project/.next (50 MB)
  • ./my-project/target (200 MB)
  • ./my-project/.venv (100 MB)
  • ./my-project/dist (25 MB)

==================================================

📊 Dry Run Summary:
  Would delete 5 folder(s) 

  → ./my-project/node_modules
  → ./my-project/.next
  → ./my-project/target
  → ./my-project/.venv
  → ./my-project/dist
  Would free 525 MB
```

## Safety Features

1. **Dry-Run Mode**: Always test with `--dry-run` first to see what would be deleted
2. **Confirmation Prompt**: By default, asks for confirmation before deleting (unless `--yes` is used)
3. **Nested Folder Handling**: Automatically filters out nested target folders to avoid redundant deletions
4. **Error Handling**: Continues processing even if individual folders fail to delete, reporting errors at the end
5. **Path Validation**: Verifies that the path exists and is a directory before proceeding

## How It Works

1. **Scanning**: Recursively walks through the specified directory tree
2. **Matching**: Identifies folders that match the target folder names
3. **Filtering**: Removes nested folders (e.g., `target/debug/build/out` is filtered if `target` is already matched)
4. **Size Calculation**: Calculates the total size of each folder before deletion
5. **Deletion**: Safely removes folders using `remove_dir_all` crate
6. **Reporting**: Provides a detailed summary of what was deleted and space freed

## Error Handling

The tool handles various error scenarios gracefully:

- **Invalid paths**: Shows an error and exits
- **Permission errors**: Reports the error but continues with other folders
- **Locked files**: Skips and reports in the summary
- **Partial deletions**: Reports failures in the final summary

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is open source and available under the MIT License.

## Disclaimer

⚠️ **Use with caution!** This tool permanently deletes files and folders. Always use `--dry-run` first to preview what will be deleted. The authors are not responsible for any data loss.
