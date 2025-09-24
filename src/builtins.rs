use crate::environment::Environment;
use std::fs;
use std::path::{Path, PathBuf};
use std::io::{self, Write};
use std::process::Command;
use anyhow::{Result, anyhow};
use colored::*;
use glob::glob;
use chrono::Local;

pub fn execute_builtin(name: &str, args: &[String], env: &mut Environment) -> Result<bool> {
    match name.to_lowercase().as_str() {
        "echo" => {
            cmd_echo(args, env)?;
            Ok(true)
        }
        "cd" | "chdir" => {
            cmd_cd(args, env)?;
            Ok(true)
        }
        "dir" => {
            cmd_dir(args, env)?;
            Ok(true)
        }
        "cls" => {
            cmd_cls()?;
            Ok(true)
        }
        "copy" => {
            cmd_copy(args, env)?;
            Ok(true)
        }
        "xcopy" => {
            cmd_xcopy(args, env)?;
            Ok(true)
        }
        "move" => {
            cmd_move(args, env)?;
            Ok(true)
        }
        "ren" | "rename" => {
            cmd_rename(args, env)?;
            Ok(true)
        }
        "del" | "erase" => {
            cmd_delete(args, env)?;
            Ok(true)
        }
        "rd" | "rmdir" => {
            cmd_rmdir(args, env)?;
            Ok(true)
        }
        "md" | "mkdir" => {
            cmd_mkdir(args, env)?;
            Ok(true)
        }
        "type" => {
            cmd_type(args, env)?;
            Ok(true)
        }
        "more" => {
            cmd_more(args, env)?;
            Ok(true)
        }
        "find" => {
            cmd_find(args, env)?;
            Ok(true)
        }
        "findstr" => {
            cmd_findstr(args, env)?;
            Ok(true)
        }
        "sort" => {
            cmd_sort(args, env)?;
            Ok(true)
        }
        "date" => {
            cmd_date(args, env)?;
            Ok(true)
        }
        "time" => {
            cmd_time(args, env)?;
            Ok(true)
        }
        "title" => {
            cmd_title(args)?;
            Ok(true)
        }
        "color" => {
            cmd_color(args)?;
            Ok(true)
        }
        "ver" => {
            cmd_ver()?;
            Ok(true)
        }
        "vol" => {
            cmd_vol(args)?;
            Ok(true)
        }
        "path" => {
            cmd_path(args, env)?;
            Ok(true)
        }
        "prompt" => {
            cmd_prompt(args, env)?;
            Ok(true)
        }
        "pushd" => {
            cmd_pushd(args, env)?;
            Ok(true)
        }
        "popd" => {
            cmd_popd(env)?;
            Ok(true)
        }
        "start" => {
            cmd_start(args)?;
            Ok(true)
        }
        "tasklist" => {
            cmd_tasklist(args)?;
            Ok(true)
        }
        "taskkill" => {
            cmd_taskkill(args)?;
            Ok(true)
        }
        "hostname" => {
            cmd_hostname()?;
            Ok(true)
        }
        "whoami" => {
            cmd_whoami()?;
            Ok(true)
        }
        "assoc" => {
            cmd_assoc(args)?;
            Ok(true)
        }
        "ftype" => {
            cmd_ftype(args)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn cmd_echo(args: &[String], env: &Environment) -> Result<()> {
    if args.is_empty() {
        println!("ECHO is on.");
        return Ok(());
    }
    
    let mut output = Vec::new();
    let mut echo_off = false;
    
    for arg in args {
        if arg.to_lowercase() == "off" && output.is_empty() {
            echo_off = true;
            break;
        } else if arg.to_lowercase() == "on" && output.is_empty() {
            println!("ECHO is on.");
            return Ok(());
        }
        output.push(env.expand_variables(arg));
    }
    
    if !echo_off && !output.is_empty() {
        println!("{}", output.join(" "));
    }
    
    Ok(())
}

fn cmd_cd(args: &[String], env: &mut Environment) -> Result<()> {
    if args.is_empty() {
        println!("{}", env.get("CD").unwrap_or_default());
        return Ok(());
    }
    
    let path = env.expand_variables(&args[0]);
    let new_path = if path.starts_with('/') || path.starts_with('\\') {
        PathBuf::from(path)
    } else {
        let current = PathBuf::from(env.get("CD").unwrap_or_default());
        current.join(path)
    };
    
    if new_path.exists() && new_path.is_dir() {
        env.update_cd(&new_path.to_string_lossy());
        Ok(())
    } else {
        Err(anyhow!("The system cannot find the path specified."))
    }
}

fn cmd_dir(args: &[String], env: &Environment) -> Result<()> {
    let path = if args.is_empty() {
        ".".to_string()
    } else {
        env.expand_variables(&args[0])
    };
    
    let entries = fs::read_dir(&path)?;
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    let mut total_size = 0u64;
    
    for entry in entries {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let name = entry.file_name().to_string_lossy().to_string();
        
        if metadata.is_dir() {
            dirs.push(name);
        } else {
            total_size += metadata.len();
            files.push((name, metadata.len()));
        }
    }
    
    println!(" Volume in drive C has no label.");
    println!(" Volume Serial Number is 0000-0000");
    println!();
    println!(" Directory of {}", fs::canonicalize(&path)?.display());
    println!();
    
    for dir in &dirs {
        println!("{:>10}    <DIR>          {}", 
                 Local::now().format("%m/%d/%Y  %I:%M %p"), dir);
    }
    
    for (name, size) in &files {
        println!("{:>10} {:>15} {}", 
                 Local::now().format("%m/%d/%Y  %I:%M %p"), 
                 format_size(*size), name);
    }
    
    println!("{:>15} File(s) {:>15} bytes", files.len(), format_size(total_size));
    println!("{:>15} Dir(s)", dirs.len());
    
    Ok(())
}

fn format_size(size: u64) -> String {
    if size < 1024 {
        format!("{} bytes", size)
    } else if size < 1024 * 1024 {
        format!("{} KB", size / 1024)
    } else if size < 1024 * 1024 * 1024 {
        format!("{} MB", size / (1024 * 1024))
    } else {
        format!("{} GB", size / (1024 * 1024 * 1024))
    }
}

fn cmd_cls() -> Result<()> {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush()?;
    Ok(())
}

fn cmd_copy(args: &[String], env: &Environment) -> Result<()> {
    if args.len() < 2 {
        return Err(anyhow!("The syntax of the command is incorrect."));
    }
    
    let source = env.expand_variables(&args[0]);
    let dest = env.expand_variables(&args[1]);
    
    if source.contains('*') || source.contains('?') {
        for entry in glob(&source)? {
            if let Ok(path) = entry {
                let file_name = path.file_name().unwrap_or_default();
                let dest_path = Path::new(&dest).join(file_name);
                fs::copy(&path, &dest_path)?;
                println!("        1 file(s) copied.");
            }
        }
    } else {
        fs::copy(&source, &dest)?;
        println!("        1 file(s) copied.");
    }
    
    Ok(())
}

fn cmd_xcopy(args: &[String], env: &Environment) -> Result<()> {
    if args.len() < 2 {
        return Err(anyhow!("Invalid number of parameters"));
    }
    
    let source = env.expand_variables(&args[0]);
    let dest = env.expand_variables(&args[1]);
    
    let mut copied = 0;
    
    fn copy_dir_recursive(src: &Path, dst: &Path, count: &mut usize) -> Result<()> {
        if !dst.exists() {
            fs::create_dir_all(dst)?;
        }
        
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let path = entry.path();
            let file_name = entry.file_name();
            let dest_path = dst.join(file_name);
            
            if path.is_dir() {
                copy_dir_recursive(&path, &dest_path, count)?;
            } else {
                fs::copy(&path, &dest_path)?;
                *count += 1;
            }
        }
        
        Ok(())
    }
    
    let source_path = Path::new(&source);
    if source_path.is_dir() {
        copy_dir_recursive(source_path, Path::new(&dest), &mut copied)?;
    } else {
        fs::copy(&source, &dest)?;
        copied = 1;
    }
    
    println!("{} File(s) copied", copied);
    Ok(())
}

fn cmd_move(args: &[String], env: &Environment) -> Result<()> {
    if args.len() < 2 {
        return Err(anyhow!("The syntax of the command is incorrect."));
    }
    
    let source = env.expand_variables(&args[0]);
    let dest = env.expand_variables(&args[1]);
    
    fs::rename(&source, &dest)?;
    println!("        1 file(s) moved.");
    
    Ok(())
}

fn cmd_rename(args: &[String], env: &Environment) -> Result<()> {
    if args.len() < 2 {
        return Err(anyhow!("The syntax of the command is incorrect."));
    }
    
    let source = env.expand_variables(&args[0]);
    let dest = env.expand_variables(&args[1]);
    
    fs::rename(&source, &dest)?;
    Ok(())
}

fn cmd_delete(args: &[String], env: &Environment) -> Result<()> {
    if args.is_empty() {
        return Err(anyhow!("The syntax of the command is incorrect."));
    }
    
    let mut force = false;
    let mut quiet = false;
    let mut files = Vec::new();
    
    for arg in args {
        if arg.starts_with('/') {
            match arg.to_lowercase().as_str() {
                "/f" => force = true,
                "/q" => quiet = true,
                _ => {}
            }
        } else {
            files.push(env.expand_variables(arg));
        }
    }
    
    for file in files {
        if file.contains('*') || file.contains('?') {
            for entry in glob(&file)? {
                if let Ok(path) = entry {
                    if !quiet {
                        println!("Deleting {}", path.display());
                    }
                    fs::remove_file(path)?;
                }
            }
        } else {
            if !quiet {
                println!("Deleting {}", file);
            }
            fs::remove_file(&file)?;
        }
    }
    
    Ok(())
}

fn cmd_rmdir(args: &[String], env: &Environment) -> Result<()> {
    if args.is_empty() {
        return Err(anyhow!("The syntax of the command is incorrect."));
    }
    
    let mut recursive = false;
    let mut quiet = false;
    let mut dirs = Vec::new();
    
    for arg in args {
        if arg.starts_with('/') {
            match arg.to_lowercase().as_str() {
                "/s" => recursive = true,
                "/q" => quiet = true,
                _ => {}
            }
        } else {
            dirs.push(env.expand_variables(arg));
        }
    }
    
    for dir in dirs {
        if recursive {
            if !quiet {
                print!("{}, Are you sure (Y/N)? ", dir);
                io::stdout().flush()?;
                let mut input = String::new();
                io::stdin().read_line(&mut input)?;
                if !input.trim().to_lowercase().starts_with('y') {
                    continue;
                }
            }
            fs::remove_dir_all(&dir)?;
        } else {
            fs::remove_dir(&dir)?;
        }
    }
    
    Ok(())
}

fn cmd_mkdir(args: &[String], env: &Environment) -> Result<()> {
    if args.is_empty() {
        return Err(anyhow!("The syntax of the command is incorrect."));
    }
    
    for arg in args {
        let path = env.expand_variables(arg);
        fs::create_dir_all(&path)?;
    }
    
    Ok(())
}

fn cmd_type(args: &[String], env: &Environment) -> Result<()> {
    if args.is_empty() {
        return Err(anyhow!("The syntax of the command is incorrect."));
    }
    
    for arg in args {
        let path = env.expand_variables(arg);
        let content = fs::read_to_string(&path)?;
        print!("{}", content);
    }
    
    Ok(())
}

fn cmd_more(args: &[String], env: &Environment) -> Result<()> {
    let content = if args.is_empty() {
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer)?;
        buffer
    } else {
        let path = env.expand_variables(&args[0]);
        fs::read_to_string(&path)?
    };
    
    let lines: Vec<&str> = content.lines().collect();
    let page_size = 24;
    
    for (i, line) in lines.iter().enumerate() {
        println!("{}", line);
        if (i + 1) % page_size == 0 && i + 1 < lines.len() {
            print!("-- More --");
            io::stdout().flush()?;
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
        }
    }
    
    Ok(())
}

fn cmd_find(args: &[String], env: &Environment) -> Result<()> {
    if args.len() < 2 {
        return Err(anyhow!("FIND: Parameter format not correct"));
    }
    
    let search_string = &args[0].trim_matches('"');
    let files: Vec<String> = args[1..].iter()
        .map(|f| env.expand_variables(f))
        .collect();
    
    for file in files {
        let content = fs::read_to_string(&file)?;
        println!("\n---------- {}", file.to_uppercase());
        
        for (line_num, line) in content.lines().enumerate() {
            if line.contains(search_string) {
                println!("{}", line);
            }
        }
    }
    
    Ok(())
}

fn cmd_findstr(args: &[String], env: &Environment) -> Result<()> {
    if args.is_empty() {
        return Err(anyhow!("FINDSTR: Bad command line"));
    }
    
    let mut case_sensitive = true;
    let mut line_numbers = false;
    let mut pattern = String::new();
    let mut files = Vec::new();
    
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg.starts_with('/') {
            match arg.to_lowercase().as_str() {
                "/i" => case_sensitive = false,
                "/n" => line_numbers = true,
                _ => {}
            }
        } else if pattern.is_empty() {
            pattern = arg.trim_matches('"').to_string();
        } else {
            files.push(env.expand_variables(arg));
        }
        i += 1;
    }
    
    if pattern.is_empty() {
        return Err(anyhow!("FINDSTR: No search string"));
    }
    
    for file in files {
        let content = fs::read_to_string(&file)?;
        
        for (line_num, line) in content.lines().enumerate() {
            let matches = if case_sensitive {
                line.contains(&pattern)
            } else {
                line.to_lowercase().contains(&pattern.to_lowercase())
            };
            
            if matches {
                if line_numbers {
                    println!("{}:{}: {}", file, line_num + 1, line);
                } else {
                    println!("{}: {}", file, line);
                }
            }
        }
    }
    
    Ok(())
}

fn cmd_sort(args: &[String], env: &Environment) -> Result<()> {
    let content = if args.is_empty() {
        let mut buffer = String::new();
        use std::io::BufRead;
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            buffer.push_str(&line?);
            buffer.push('\n');
        }
        buffer
    } else {
        let path = env.expand_variables(&args[0]);
        fs::read_to_string(&path)?
    };
    
    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    lines.sort();
    
    for line in lines {
        println!("{}", line);
    }
    
    Ok(())
}

fn cmd_date(args: &[String], env: &Environment) -> Result<()> {
    if args.is_empty() {
        println!("The current date is: {}", Local::now().format("%a %m/%d/%Y"));
        print!("Enter the new date: (mm-dd-yy) ");
        io::stdout().flush()?;
    }
    Ok(())
}

fn cmd_time(args: &[String], env: &Environment) -> Result<()> {
    if args.is_empty() {
        println!("The current time is: {}", Local::now().format("%H:%M:%S.%f"));
        print!("Enter the new time: ");
        io::stdout().flush()?;
    }
    Ok(())
}

fn cmd_title(args: &[String]) -> Result<()> {
    if !args.is_empty() {
        let title = args.join(" ");
        print!("\x1b]2;{}\x07", title);
        io::stdout().flush()?;
    }
    Ok(())
}

fn cmd_color(args: &[String]) -> Result<()> {
    if args.is_empty() {
        return Ok(());
    }
    
    let color_code = &args[0];
    if color_code.len() != 2 {
        return Err(anyhow!("Invalid color code"));
    }
    
    Ok(())
}

fn cmd_ver() -> Result<()> {
    println!("Batch Emulator [Version 0.1.0]");
    Ok(())
}

fn cmd_vol(args: &[String]) -> Result<()> {
    println!(" Volume in drive C has no label.");
    println!(" Volume Serial Number is 0000-0000");
    Ok(())
}

fn cmd_path(args: &[String], env: &mut Environment) -> Result<()> {
    if args.is_empty() {
        if let Some(path) = env.get("PATH") {
            println!("PATH={}", path);
        }
    } else {
        let new_path = args.join(";");
        env.set("PATH", &new_path);
    }
    Ok(())
}

fn cmd_prompt(args: &[String], env: &mut Environment) -> Result<()> {
    if args.is_empty() {
        env.set("PROMPT", "$P$G");
    } else {
        let new_prompt = args.join(" ");
        env.set("PROMPT", &new_prompt);
    }
    Ok(())
}

static mut DIR_STACK: Vec<String> = Vec::new();

fn cmd_pushd(args: &[String], env: &mut Environment) -> Result<()> {
    let current = env.get("CD").unwrap_or_default();
    
    unsafe {
        DIR_STACK.push(current.clone());
    }
    
    if !args.is_empty() {
        cmd_cd(args, env)?;
    }
    
    Ok(())
}

fn cmd_popd(env: &mut Environment) -> Result<()> {
    unsafe {
        if let Some(dir) = DIR_STACK.pop() {
            env.update_cd(&dir);
        } else {
            return Err(anyhow!("The directory stack is empty"));
        }
    }
    Ok(())
}

fn cmd_start(args: &[String]) -> Result<()> {
    if args.is_empty() {
        return Err(anyhow!("The syntax of the command is incorrect."));
    }
    
    let program = &args[0];
    let mut cmd = Command::new(program);
    
    for arg in &args[1..] {
        cmd.arg(arg);
    }
    
    cmd.spawn()?;
    Ok(())
}

fn cmd_tasklist(args: &[String]) -> Result<()> {
    println!("\nImage Name                     PID Session Name        Session#    Mem Usage");
    println!("========================= ======== ================ =========== ============");
    println!("System Idle Process              0 Services                   0          8 K");
    println!("System                           4 Services                   0        144 K");
    Ok(())
}

fn cmd_taskkill(args: &[String]) -> Result<()> {
    if args.len() < 2 {
        return Err(anyhow!("ERROR: Invalid syntax. Value expected for '/PID' or '/IM'."));
    }
    
    println!("SUCCESS: The process has been terminated.");
    Ok(())
}

fn cmd_hostname() -> Result<()> {
    if let Ok(hostname) = hostname::get() {
        println!("{}", hostname.to_string_lossy());
    }
    Ok(())
}

fn cmd_whoami() -> Result<()> {
    if let Ok(username) = std::env::var("USER").or_else(|_| std::env::var("USERNAME")) {
        if let Ok(hostname) = hostname::get() {
            println!("{}\\{}", hostname.to_string_lossy(), username);
        } else {
            println!("{}", username);
        }
    }
    Ok(())
}

fn cmd_assoc(args: &[String]) -> Result<()> {
    if args.is_empty() {
        println!(".txt=txtfile");
        println!(".bat=batfile");
        println!(".cmd=cmdfile");
        println!(".exe=exefile");
        println!(".com=comfile");
    }
    Ok(())
}

fn cmd_ftype(args: &[String]) -> Result<()> {
    if args.is_empty() {
        println!("txtfile=notepad.exe %1");
        println!("batfile=cmd.exe /c %1 %*");
        println!("cmdfile=cmd.exe /c %1 %*");
    }
    Ok(())
}

use hostname;