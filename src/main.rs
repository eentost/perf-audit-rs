use clap::{Parser, Subcommand};
use std::fs;
use std::path::Path;
use std::time::Instant;
use log::*;
use colored::*;

mod performance;
mod security;
mod utils;

use performance::PerformanceAnalyzer;
use security::SecurityAuditor;

#[derive(Parser)]
#[command(name = "perf-audit")]
#[command(about = "High-performance analysis and security audit tools", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze system performance metrics
    #[command(alias = "perf")]
    Performance {
        #[arg(short, long)]
        duration: Option<u64>,
        
        #[arg(short, long)]
        output: Option<String>,
    },
    
    /// Run comprehensive security audit
    #[command(alias = "sec")]
    Security {
        #[arg(short, long)]
        path: Option<String>,
        
        #[arg(short, long)]
        depth: Option<usize>,
        
        #[arg(short, long)]
        output: Option<String>,
    },
    
    /// Run both performance and security checks
    Full {
        #[arg(short, long)]
        output: Option<String>,
    },
}

fn main() {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Performance { duration, output } => {
            run_performance_analysis(duration, output);
        }
        Commands::Security { path, depth, output } => {
            run_security_audit(path, depth, output);
        }
        Commands::Full { output } => {
            info!("{}" , "Starting full analysis...".bold());
            run_performance_analysis(Some(10), output.clone());
            run_security_audit(None, Some(3), output);
        }
    }
}

fn run_performance_analysis(duration: Option<u64>, output: Option<String>) {
    let start = Instant::now();
    info!("{}" , "Initializing Performance Analyzer...".cyan());
    
    let analyzer = PerformanceAnalyzer::new();
    let metrics = analyzer.collect_metrics(duration.unwrap_or(5));
    
    println!("\n{}" , "=== Performance Analysis Results ===".bold().green());
    metrics.print_report();
    
    if let Some(path) = output {
        if let Ok(_) = metrics.save_to_file(&path) {
            info!("Report saved to {}", path);
        }
    }
    
    info!("Analysis completed in {:?}", start.elapsed());
}

fn run_security_audit(path: Option<String>, depth: Option<usize>, output: Option<String>) {
    let start = Instant::now();
    info!("{}" , "Initializing Security Auditor...".cyan());
    
    let target_path = path.unwrap_or_else(|| ".".to_string());
    let depth = depth.unwrap_or(5);
    
    let mut auditor = SecurityAuditor::new(&target_path, depth);
    let findings = auditor.run_audit();
    
    println!("\n{}" , "=== Security Audit Results ===".bold().red());
    findings.print_report();
    
    if let Some(path) = output {
        if let Ok(_) = findings.save_to_file(&path) {
            info!("Report saved to {}", path);
        }
    }
    
    info!("Audit completed in {:?}", start.elapsed());
}
