mod parser;
mod executor;
mod environment;
mod builtins;

use clap::{Parser, Subcommand};
use std::fs;
use std::io::{self, Write, BufRead};
use std::path::Path;
use anyhow::Result;
use colored::*;

#[derive(Parser)]
#[command(name = "batch-emulator")]
#[command(author = "Your Name")]
#[command(version = "0.1.0")]
#[command(about = "A Rust-based batch command emulator", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    
    #[arg(short, long, help = "Script file to execute")]
    file: Option<String>,
    
    #[arg(short, long, help = "Execute a command directly")]
    command_str: Option<String>,
    
    #[arg(short, long, help = "Enable verbose output")]
    verbose: bool,
    
    #[arg(short, long, help = "Enable echo mode")]
    echo: bool,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Run the interactive shell")]
    Shell,
    
    #[command(about = "Execute a batch script file")]
    Run {
        #[arg(help = "Path to the batch file")]
        script: String,
        
        #[arg(help = "Arguments to pass to the script")]
        args: Vec<String>,
    },
    
    #[command(about = "Parse and validate a batch file without executing")]
    Parse {
        #[arg(help = "Path to the batch file")]
        script: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match &cli.command {
        Some(Commands::Shell) => {
            run_interactive_shell(cli.echo)?;
        }
        Some(Commands::Run { script, args }) => {
            run_script(script, args, cli.verbose, cli.echo)?;
        }
        Some(Commands::Parse { script }) => {
            parse_script(script)?;
        }
        None => {
            if let Some(file) = &cli.file {
                run_script(file, &Vec::new(), cli.verbose, cli.echo)?;
            } else if let Some(cmd) = &cli.command_str {
                execute_command(cmd)?;
            } else {
                run_interactive_shell(cli.echo)?;
            }
        }
    }
    
    Ok(())
}

fn run_interactive_shell(echo_mode: bool) -> Result<()> {
    println!("{}", "Batch Emulator [Version 0.1.0]".bright_cyan());
    println!("{}", "(c) 2024 Batch Emulator. Type 'exit' to quit.".bright_cyan());
    println!();
    
    let mut executor = executor::Executor::new();
    let stdin = io::stdin();
    
    loop {
        print!("{}", format!("{}> ", executor.env.get("CD").unwrap_or_else(|| ".".to_string())).bright_green());
        io::stdout().flush()?;
        
        let mut line = String::new();
        stdin.lock().read_line(&mut line)?;
        
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        
        if trimmed.to_lowercase() == "exit" {
            break;
        }
        
        if echo_mode {
            println!("{}", trimmed.bright_yellow());
        }
        
        match parser::parse_batch_script(trimmed) {
            Ok(statements) => {
                for stmt in statements {
                    if let Err(e) = executor.execute_statement(&stmt, &[]) {
                        eprintln!("{}: {}", "Error".bright_red(), e);
                    }
                }
            }
            Err(e) => {
                eprintln!("{}: {}", "Parse error".bright_red(), e);
            }
        }
    }
    
    Ok(())
}

fn run_script(script_path: &str, args: &[String], verbose: bool, echo_mode: bool) -> Result<()> {
    if !Path::new(script_path).exists() {
        eprintln!("{}: File not found: {}", "Error".bright_red(), script_path);
        return Ok(());
    }
    
    let content = fs::read_to_string(script_path)?;
    
    if verbose {
        println!("{}", format!("Executing script: {}", script_path).bright_cyan());
    }
    
    let mut executor = executor::Executor::new();
    
    for (i, arg) in args.iter().enumerate() {
        executor.env.set(&format!("{}", i + 1), arg);
    }
    executor.env.set("0", script_path);
    executor.env.set("*", &args.join(" "));
    
    match parser::parse_batch_script(&content) {
        Ok(statements) => {
            if verbose {
                println!("{}", format!("Parsed {} statements", statements.len()).bright_cyan());
            }
            
            if echo_mode {
                for stmt in &statements {
                    println!("{}: {:?}", "Statement".bright_yellow(), stmt);
                }
            }
            
            let exit_code = executor.execute_script(statements)?;
            
            if verbose {
                println!("{}", format!("Script exited with code: {}", exit_code).bright_cyan());
            }
            
            std::process::exit(exit_code);
        }
        Err(e) => {
            eprintln!("{}: {}", "Parse error".bright_red(), e);
        }
    }
    
    Ok(())
}

fn parse_script(script_path: &str) -> Result<()> {
    if !Path::new(script_path).exists() {
        eprintln!("{}: File not found: {}", "Error".bright_red(), script_path);
        return Ok(());
    }
    
    let content = fs::read_to_string(script_path)?;
    
    match parser::parse_batch_script(&content) {
        Ok(statements) => {
            println!("{}", format!("Successfully parsed {} statements:", statements.len()).bright_green());
            for (i, stmt) in statements.iter().enumerate() {
                println!("  {}: {:?}", i + 1, stmt);
            }
        }
        Err(e) => {
            eprintln!("{}: {}", "Parse error".bright_red(), e);
        }
    }
    
    Ok(())
}

fn execute_command(cmd: &str) -> Result<()> {
    let mut executor = executor::Executor::new();
    
    match parser::parse_batch_script(cmd) {
        Ok(statements) => {
            for stmt in statements {
                if let Err(e) = executor.execute_statement(&stmt, &[]) {
                    eprintln!("{}: {}", "Error".bright_red(), e);
                }
            }
        }
        Err(e) => {
            eprintln!("{}: {}", "Parse error".bright_red(), e);
        }
    }
    
    Ok(())
}
