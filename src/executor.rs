use crate::parser::{Statement, Command, IfStatement, ForStatement, CallStatement, SetStatement, 
                      Redirection, RedirectionKind, IfCondition, ComparisonOp, ForOptions, SetOptions};
use crate::environment::Environment;
use crate::builtins::execute_builtin;
use std::process::{Command as ProcessCommand, Stdio};
use std::fs::{File, OpenOptions};
use std::io::{self, Write, Read, BufRead, BufReader};
use std::path::Path;
use glob::glob;
use anyhow::{Result, anyhow};

pub struct Executor {
    pub env: Environment,
    labels: std::collections::HashMap<String, usize>,
    call_stack: Vec<usize>,
    current_line: usize,
    exit_code: i32,
    should_exit: bool,
}

impl Executor {
    pub fn new() -> Self {
        Self {
            env: Environment::new(),
            labels: std::collections::HashMap::new(),
            call_stack: Vec::new(),
            current_line: 0,
            exit_code: 0,
            should_exit: false,
        }
    }

    pub fn execute_script(&mut self, statements: Vec<Statement>) -> Result<i32> {
        self.scan_labels(&statements);
        self.current_line = 0;

        while self.current_line < statements.len() && !self.should_exit {
            let stmt = statements[self.current_line].clone();
            self.execute_statement(&stmt, &statements)?;
            self.current_line += 1;
        }

        Ok(self.exit_code)
    }

    fn scan_labels(&mut self, statements: &[Statement]) {
        for (i, stmt) in statements.iter().enumerate() {
            if let Statement::Label(label) = stmt {
                self.labels.insert(label.clone(), i);
            }
        }
    }

    pub fn execute_statement(&mut self, stmt: &Statement, all_statements: &[Statement]) -> Result<()> {
        match stmt {
            Statement::Command(cmd) => {
                self.exit_code = self.execute_command(cmd)?;
            }
            Statement::Label(_) => {}
            Statement::Comment(_) | Statement::Rem(_) | Statement::Empty => {}
            Statement::If(if_stmt) => {
                self.execute_if(if_stmt, all_statements)?;
            }
            Statement::For(for_stmt) => {
                self.execute_for(for_stmt)?;
            }
            Statement::Goto(label) => {
                self.execute_goto(label)?;
            }
            Statement::Call(call_stmt) => {
                self.execute_call(call_stmt, all_statements)?;
            }
            Statement::Set(set_stmt) => {
                self.execute_set(set_stmt)?;
            }
            Statement::Exit(code) => {
                self.exit_code = code.unwrap_or(self.exit_code);
                self.should_exit = true;
            }
            Statement::Pause => {
                println!("Press any key to continue . . .");
                let mut buffer = String::new();
                io::stdin().read_line(&mut buffer)?;
            }
        }
        Ok(())
    }

    pub fn execute_command(&mut self, cmd: &Command) -> Result<i32> {
        let expanded_cmd = self.expand_command(cmd)?;
        
        if execute_builtin(&expanded_cmd.name, &expanded_cmd.args, &mut self.env)? {
            return Ok(0);
        }

        let mut process = ProcessCommand::new(&expanded_cmd.name);
        
        for arg in &expanded_cmd.args {
            process.arg(arg);
        }

        for (key, value) in self.env.get_all() {
            process.env(key, value);
        }

        let mut stdin_config = Stdio::inherit();
        let mut stdout_config = Stdio::inherit();
        let mut stderr_config = Stdio::inherit();

        for redir in &expanded_cmd.redirections {
            match redir.kind {
                RedirectionKind::Input => {
                    let file = File::open(&redir.target)?;
                    stdin_config = Stdio::from(file);
                }
                RedirectionKind::Output => {
                    let file = File::create(&redir.target)?;
                    stdout_config = Stdio::from(file);
                }
                RedirectionKind::Append => {
                    let file = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&redir.target)?;
                    stdout_config = Stdio::from(file);
                }
                RedirectionKind::ErrorOutput => {
                    let file = File::create(&redir.target)?;
                    stderr_config = Stdio::from(file);
                }
                RedirectionKind::ErrorAppend => {
                    let file = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&redir.target)?;
                    stderr_config = Stdio::from(file);
                }
            }
        }

        if let Some(pipe_cmd) = &expanded_cmd.pipe_to {
            stdout_config = Stdio::piped();
        }

        process.stdin(stdin_config);
        process.stdout(stdout_config);
        process.stderr(stderr_config);

        let mut child = process.spawn()?;

        if let Some(pipe_cmd) = &expanded_cmd.pipe_to {
            if let Some(stdout) = child.stdout.take() {
                let mut pipe_process = ProcessCommand::new(&pipe_cmd.name);
                for arg in &pipe_cmd.args {
                    pipe_process.arg(arg);
                }
                pipe_process.stdin(Stdio::from(stdout));
                let pipe_child = pipe_process.spawn()?;
                let pipe_status = pipe_child.wait_with_output()?;
                child.wait()?;
                return Ok(pipe_status.status.code().unwrap_or(1));
            }
        }

        let status = child.wait()?;
        Ok(status.code().unwrap_or(1))
    }

    fn expand_command(&mut self, cmd: &Command) -> Result<Command> {
        let expanded_name = self.env.expand_variables(&cmd.name);
        let expanded_args: Vec<String> = cmd.args.iter()
            .map(|arg| self.env.expand_variables(arg))
            .collect();
        
        let expanded_redirections: Vec<Redirection> = cmd.redirections.iter()
            .map(|r| Redirection {
                kind: r.kind.clone(),
                target: self.env.expand_variables(&r.target),
            })
            .collect();

        let expanded_pipe = if let Some(pipe) = &cmd.pipe_to {
            Some(Box::new(self.expand_command(pipe)?))
        } else {
            None
        };

        Ok(Command {
            name: expanded_name,
            args: expanded_args,
            redirections: expanded_redirections,
            pipe_to: expanded_pipe,
        })
    }

    fn execute_if(&mut self, if_stmt: &IfStatement, all_statements: &[Statement]) -> Result<()> {
        let condition_met = self.evaluate_condition(&if_stmt.condition, if_stmt.negated)?;
        
        if condition_met {
            for stmt in &if_stmt.then_branch {
                self.execute_statement(stmt, all_statements)?;
            }
        } else if let Some(else_branch) = &if_stmt.else_branch {
            for stmt in else_branch {
                self.execute_statement(stmt, all_statements)?;
            }
        }
        
        Ok(())
    }

    fn evaluate_condition(&self, condition: &IfCondition, negated: bool) -> Result<bool> {
        let result = match condition {
            IfCondition::ErrorLevel(level) => self.exit_code >= *level,
            IfCondition::Exist(path) => {
                let expanded_path = self.env.expand_variables(path);
                Path::new(&expanded_path).exists()
            }
            IfCondition::Defined(var) => self.env.get(var).is_some(),
            IfCondition::StringComparison(left, op, right) => {
                let left_expanded = self.env.expand_variables(left);
                let right_expanded = self.env.expand_variables(right);
                match op {
                    ComparisonOp::Equal => left_expanded == right_expanded,
                    ComparisonOp::NotEqual => left_expanded != right_expanded,
                    ComparisonOp::LessThan => left_expanded < right_expanded,
                    ComparisonOp::LessThanOrEqual => left_expanded <= right_expanded,
                    ComparisonOp::GreaterThan => left_expanded > right_expanded,
                    ComparisonOp::GreaterThanOrEqual => left_expanded >= right_expanded,
                }
            }
        };
        
        Ok(if negated { !result } else { result })
    }

    fn execute_for(&mut self, for_stmt: &ForStatement) -> Result<()> {
        let items = self.get_for_items(&for_stmt.options)?;
        
        for item in items {
            self.env.set(&for_stmt.variable, &item);
            for stmt in &for_stmt.body {
                self.execute_statement(stmt, &[])?;
            }
        }
        
        Ok(())
    }

    fn get_for_items(&self, options: &ForOptions) -> Result<Vec<String>> {
        match options {
            ForOptions::InList(items) => {
                Ok(items.iter().map(|s| self.env.expand_variables(s)).collect())
            }
            ForOptions::InFiles(pattern) => {
                let expanded_pattern = self.env.expand_variables(pattern);
                let mut results = Vec::new();
                for entry in glob(&expanded_pattern)? {
                    if let Ok(path) = entry {
                        results.push(path.to_string_lossy().to_string());
                    }
                }
                Ok(results)
            }
            ForOptions::Range { start, step, end } => {
                let mut results = Vec::new();
                let mut current = *start;
                while (step > &0 && current <= *end) || (step < &0 && current >= *end) {
                    results.push(current.to_string());
                    current += step;
                }
                Ok(results)
            }
            ForOptions::Command(cmd) => {
                let expanded_cmd = self.env.expand_variables(cmd);
                let output = ProcessCommand::new("cmd")
                    .args(&["/c", &expanded_cmd])
                    .output()?;
                let output_str = String::from_utf8_lossy(&output.stdout);
                Ok(output_str.lines().map(|s| s.to_string()).collect())
            }
        }
    }

    fn execute_goto(&mut self, label: &str) -> Result<()> {
        if let Some(&line_num) = self.labels.get(label) {
            self.current_line = line_num;
        } else {
            return Err(anyhow!("Label '{}' not found", label));
        }
        Ok(())
    }

    fn execute_call(&mut self, call_stmt: &CallStatement, all_statements: &[Statement]) -> Result<()> {
        let expanded_target = self.env.expand_variables(&call_stmt.target);
        
        if expanded_target.starts_with(':') {
            let label = expanded_target.trim_start_matches(':');
            if let Some(&line_num) = self.labels.get(label) {
                self.call_stack.push(self.current_line);
                
                for (i, arg) in call_stmt.args.iter().enumerate() {
                    self.env.set(&format!("{}", i + 1), &self.env.expand_variables(arg));
                }
                
                self.current_line = line_num;
            } else {
                return Err(anyhow!("Label '{}' not found", label));
            }
        } else {
            let mut cmd = ProcessCommand::new(&expanded_target);
            for arg in &call_stmt.args {
                cmd.arg(&self.env.expand_variables(arg));
            }
            let status = cmd.status()?;
            self.exit_code = status.code().unwrap_or(1);
        }
        
        Ok(())
    }

    fn execute_set(&mut self, set_stmt: &SetStatement) -> Result<()> {
        match &set_stmt.options {
            SetOptions::Normal => {
                if let Some(value) = &set_stmt.value {
                    let expanded_value = self.env.expand_variables(value);
                    self.env.set(&set_stmt.variable, &expanded_value);
                } else if set_stmt.variable.is_empty() {
                    for (key, value) in self.env.get_all() {
                        println!("{}={}", key, value);
                    }
                } else {
                    if let Some(value) = self.env.get(&set_stmt.variable) {
                        println!("{}={}", set_stmt.variable, value);
                    }
                }
            }
            SetOptions::Arithmetic => {
                if let Some(expr) = &set_stmt.value {
                    let result = self.evaluate_arithmetic(expr)?;
                    self.env.set(&set_stmt.variable, &result.to_string());
                }
            }
            SetOptions::Prompt => {
                if let Some(prompt) = &set_stmt.value {
                    print!("{}", self.env.expand_variables(prompt));
                    io::stdout().flush()?;
                }
                let mut input = String::new();
                io::stdin().read_line(&mut input)?;
                self.env.set(&set_stmt.variable, input.trim());
            }
        }
        Ok(())
    }

    fn evaluate_arithmetic(&self, expr: &str) -> Result<i32> {
        let expanded = self.env.expand_variables(expr);
        let trimmed = expanded.trim();
        
        if let Ok(num) = trimmed.parse::<i32>() {
            return Ok(num);
        }
        
        if trimmed.contains('+') {
            let parts: Vec<&str> = trimmed.split('+').collect();
            if parts.len() == 2 {
                let left = self.evaluate_arithmetic(parts[0])?;
                let right = self.evaluate_arithmetic(parts[1])?;
                return Ok(left + right);
            }
        }
        
        if trimmed.contains('-') && !trimmed.starts_with('-') {
            let parts: Vec<&str> = trimmed.split('-').collect();
            if parts.len() == 2 {
                let left = self.evaluate_arithmetic(parts[0])?;
                let right = self.evaluate_arithmetic(parts[1])?;
                return Ok(left - right);
            }
        }
        
        if trimmed.contains('*') {
            let parts: Vec<&str> = trimmed.split('*').collect();
            if parts.len() == 2 {
                let left = self.evaluate_arithmetic(parts[0])?;
                let right = self.evaluate_arithmetic(parts[1])?;
                return Ok(left * right);
            }
        }
        
        if trimmed.contains('/') {
            let parts: Vec<&str> = trimmed.split('/').collect();
            if parts.len() == 2 {
                let left = self.evaluate_arithmetic(parts[0])?;
                let right = self.evaluate_arithmetic(parts[1])?;
                if right == 0 {
                    return Err(anyhow!("Division by zero"));
                }
                return Ok(left / right);
            }
        }
        
        Err(anyhow!("Invalid arithmetic expression: {}", expr))
    }
}