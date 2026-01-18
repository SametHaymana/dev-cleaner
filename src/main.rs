mod matcher;
mod walker;
mod cleaner;
mod output;

use clap::Parser;
use colored::Colorize;
use std::path::PathBuf;
use crate::walker::find_target_folders;
use crate::cleaner::{clean_folders, filter_nested_folders};
use crate::output::*;

/// Dev Cleaner - Remove dependency and build folders to free up disk space
#[derive(Parser, Debug)]
#[command(name = "dev-cleaner")]
#[command(about = "A tool to clean dependency and build folders (node_modules, .venv, target, etc.)", long_about = None)]
struct Args {
    /// Path to directory to clean
    #[arg(value_name = "PATH")]
    path: PathBuf,

    /// Dry run mode - preview what would be deleted without actually deleting
    #[arg(short = 'n', long = "dry-run")]
    dry_run: bool,

    /// Skip confirmation prompt and proceed with deletion
    #[arg(short = 'y', long = "yes")]
    yes: bool,

    /// Verbose output - show all folders that will be deleted
    #[arg(short = 'v', long = "verbose")]
    verbose: bool,
}

fn main() {
    let args = Args::parse();

    print_header();

    // Validate path
    if !args.path.exists() {
        print_error(&format!("Path does not exist: {}", args.path.display()));
        std::process::exit(1);
    }

    if !args.path.is_dir() {
        print_error(&format!("Path is not a directory: {}", args.path.display()));
        std::process::exit(1);
    }

    print_info(&format!("Scanning: {}", args.path.display()));

    // Find target folders
    let folders = match find_target_folders(&args.path) {
        Ok(folders) => folders,
        Err(e) => {
            print_error(&format!("Error scanning directory: {}", e));
            std::process::exit(1);
        }
    };

    if folders.is_empty() {
        print_found_folders(&folders, args.verbose);
        return;
    }

    // Print found folders
    print_found_folders(&folders, args.verbose);

    // Calculate total size
    let total_size: u64 = folders.iter().map(|f| f.size).sum();

    // Show dry-run message if applicable
    if args.dry_run {
        print_dry_run();
    }

    // Ask for confirmation unless --yes flag is set or dry-run mode
    let should_proceed = if args.dry_run {
        true // Always proceed in dry-run mode
    } else if args.yes {
        true // Skip confirmation if --yes flag is set
    } else {
        print_confirmation_prompt(folders.len(), total_size)
    };

    if !should_proceed {
        println!("\n{}", "Operation cancelled.".bright_yellow());
        return;
    }

    // Filter nested folders to get the actual folders that will be deleted
    let filtered_folders = filter_nested_folders(&folders);
    
    // Show folders that will be deleted (before confirmation in non-dry-run, or always in dry-run)
    if args.dry_run || args.verbose {
        print_folders_to_delete(&filtered_folders, 50);
    }

    // Clean the folders
    if !args.dry_run {
        println!("\n{}", "Starting cleanup...".bright_cyan());
        
        // Show progress for each folder
        for (index, folder) in filtered_folders.iter().enumerate() {
            let path_str = folder.path.to_string_lossy();
            print_progress(index + 1, filtered_folders.len(), &path_str);
        }
        println!(); // New line after progress
    }

    let result = match clean_folders(&folders, args.dry_run) {
        Ok(result) => result,
        Err(e) => {
            print_error(&format!("Error during cleanup: {}", e));
            std::process::exit(1);
        }
    };

    // Print summary with deleted folders list
    print_summary(&result, args.dry_run, Some(&filtered_folders));
}