use colored::*;
use crate::walker::TargetFolder;
use crate::cleaner::{CleanResult, format_size};

/// Print the header/banner
pub fn print_header() {
    println!("{}", "Dev Cleaner".bright_cyan().bold());
    println!("{}", "=".repeat(50).bright_black());
}

/// Print found target folders
pub fn print_found_folders(folders: &[TargetFolder], verbose: bool) {
    if folders.is_empty() {
        println!("{}", "No target folders found.".yellow());
        return;
    }

    println!(
        "\n{} {} {}",
        "Found".bright_green(),
        folders.len().to_string().bright_white().bold(),
        "target folder(s) to clean:".bright_green()
    );

    if verbose {
        println!();
        for folder in folders {
            let size_str = format_size(folder.size);
            println!(
                "  {} {} ({})",
                "•".bright_cyan(),
                folder.path.to_string_lossy().bright_white(),
                size_str.bright_black()
            );
        }
    } else {
        // Just show count and total size
        let total_size: u64 = folders.iter().map(|f| f.size).sum();
        println!(
            "  Total size: {}",
            format_size(total_size).bright_white().bold()
        );
    }
}

/// Print dry-run message
pub fn print_dry_run() {
    println!("\n{}", "DRY RUN MODE - No files will be deleted".bright_yellow().bold());
}

/// Print confirmation prompt
pub fn print_confirmation_prompt(folder_count: usize, total_size: u64) -> bool {
    println!("\n{}", "⚠️  WARNING: This will permanently delete the following:".bright_red().bold());
    println!(
        "  • {} folder(s)",
        folder_count.to_string().bright_white().bold()
    );
    println!(
        "  • Total size: {}",
        format_size(total_size).bright_white().bold()
    );
    print!("\n{}", "Do you want to continue? [y/N]: ".bright_yellow());
    
    use std::io::{self, Write};
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    input.trim().to_lowercase() == "y" || input.trim().to_lowercase() == "yes"
}

/// Print progress message
pub fn print_progress(current: usize, total: usize, path: &str) {
    print!(
        "\r{} [{}/{}] Cleaning: {}",
        "⏳".bright_cyan(),
        current.to_string().bright_white(),
        total.to_string().bright_white(),
        path.bright_black()
    );
    use std::io::{self, Write};
    io::stdout().flush().unwrap();
}

/// Print folders that will be deleted
pub fn print_folders_to_delete(folders: &[&TargetFolder], max_display: usize) {
    let total = folders.len();
    let display_count = total.min(max_display);
    
    println!("\n{} {} folder(s) to be deleted:", "📁".bright_cyan(), total.to_string().bright_white().bold());
    println!();
    
    for folder in folders.iter().take(display_count) {
        let size_str = format_size(folder.size);
        println!(
            "  {} {} ({})",
            "•".bright_cyan(),
            folder.path.to_string_lossy().bright_white(),
            size_str.bright_black()
        );
    }
    
    if total > display_count {
        println!(
            "  {} ... and {} more folder(s)",
            "•".bright_black(),
            (total - display_count).to_string().bright_black()
        );
    }
}

/// Print cleaning result summary
pub fn print_summary(result: &CleanResult, dry_run: bool, deleted_folders: Option<&[&TargetFolder]>) {
    println!("\n{}", "=".repeat(50).bright_black());
    
    if dry_run {
        println!("{}", "\n📊 Dry Run Summary:".bright_cyan().bold());
    } else {
        println!("{}", "\n✅ Cleaning Complete!".bright_green().bold());
    }
    
    println!(
        "  {} {} folder(s) {}",
        if dry_run { "Would delete" } else { "Deleted" },
        result.success_count.to_string().bright_white().bold(),
        if dry_run { "" } else { "successfully" }
    );
    
    // Show deleted folders in summary only if there are few (10 or less) for brevity
    if let Some(folders) = deleted_folders {
        if !folders.is_empty() && folders.len() <= 10 {
            println!();
            for folder in folders.iter() {
                println!(
                    "  {} {}",
                    if dry_run { "→" } else { "✓" },
                    folder.path.to_string_lossy().bright_white()
                );
            }
        }
    }
    
    // Make the cleaned file size more prominent
    if !dry_run && result.total_size_freed > 0 {
        println!();
        println!(
            "  {} {} {}",
            "💾".bright_green(),
            "Cleaned file size:".bright_green().bold(),
            format_size(result.total_size_freed).bright_white().bold()
        );
    } else {
        println!(
            "  {} {}",
            if dry_run { "Would free" } else { "Freed" },
            format_size(result.total_size_freed).bright_white().bold()
        );
    }
    
    if result.error_count > 0 {
        println!(
            "\n{} {} error(s) occurred:",
            "⚠️".bright_red(),
            result.error_count.to_string().bright_red().bold()
        );
        for (path, error) in &result.errors {
            println!(
                "  {} {}: {}",
                "✗".bright_red(),
                path.bright_white(),
                error.bright_red()
            );
        }
    }
    
    println!();
}

/// Print error message
pub fn print_error(message: &str) {
    eprintln!("{} {}", "❌ Error:".bright_red().bold(), message.bright_red());
}

/// Print info message
pub fn print_info(message: &str) {
    println!("{} {}", "ℹ️".bright_cyan(), message.bright_white());
}