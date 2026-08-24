#!/usr/bin/env rust-script

//! This is a helper script for quick tasks
//!
//! ```cargo
//! [dependencies]
//! ```

use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 {
        print_usage();
        return;
    }

    match args[1].as_str() {
        "test" => run_tests(),
        "check" => run_check(),
        "format" => run_format(),
        "clean" => run_clean(),
        "build" => run_build(),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            print_usage();
        }
    }
}

fn print_usage() {
    println!("CleanMagic Helper Script");
    println!("\nUsage: script <command>\n");
    println!("Commands:");
    println!("  test     - Run all tests");
    println!("  check    - Run cargo check");
    println!("  format   - Format code");
    println!("  clean    - Clean build artifacts");
    println!("  build    - Build release binary");
}

fn run_tests() {
    println!("Running tests...");
    let status = Command::new("cargo")
        .arg("test")
        .arg("--verbose")
        .status()
        .expect("Failed to run tests");
    
    std::process::exit(status.code().unwrap_or(1));
}

fn run_check() {
    println!("Running cargo check...");
    let status = Command::new("cargo")
        .arg("check")
        .status()
        .expect("Failed to run check");
    
    std::process::exit(status.code().unwrap_or(1));
}

fn run_format() {
    println!("Formatting code...");
    let status = Command::new("cargo")
        .arg("fmt")
        .arg("--all")
        .status()
        .expect("Failed to format");
    
    std::process::exit(status.code().unwrap_or(1));
}

fn run_clean() {
    println!("Cleaning build artifacts...");
    let status = Command::new("cargo")
        .arg("clean")
        .status()
        .expect("Failed to clean");
    
    std::process::exit(status.code().unwrap_or(1));
}

fn run_build() {
    println!("Building release...");
    let status = Command::new("cargo")
        .arg("build")
        .arg("--release")
        .status()
        .expect("Failed to build");
    
    std::process::exit(status.code().unwrap_or(1));
}
