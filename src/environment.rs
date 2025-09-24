use std::collections::HashMap;
use std::env;
use chrono::Local;
use dirs;

pub struct Environment {
    variables: HashMap<String, String>,
    system_vars: HashMap<String, String>,
}

impl Environment {
    pub fn new() -> Self {
        let mut env = Self {
            variables: HashMap::new(),
            system_vars: HashMap::new(),
        };
        
        env.init_system_variables();
        env.load_environment_variables();
        
        env
    }

    fn init_system_variables(&mut self) {
        self.system_vars.insert("CD".to_string(), env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string());
        
        self.system_vars.insert("DATE".to_string(), Local::now().format("%m/%d/%Y").to_string());
        self.system_vars.insert("TIME".to_string(), Local::now().format("%H:%M:%S.%f").to_string());
        
        self.system_vars.insert("RANDOM".to_string(), rand::random::<u16>().to_string());
        
        self.system_vars.insert("ERRORLEVEL".to_string(), "0".to_string());
        
        if let Ok(username) = env::var("USER").or_else(|_| env::var("USERNAME")) {
            self.system_vars.insert("USERNAME".to_string(), username);
        }
        
        if let Ok(computername) = env::var("COMPUTERNAME").or_else(|_| env::var("HOSTNAME")) {
            self.system_vars.insert("COMPUTERNAME".to_string(), computername);
        }
        
        if let Some(home_dir) = dirs::home_dir() {
            self.system_vars.insert("USERPROFILE".to_string(), home_dir.to_string_lossy().to_string());
            self.system_vars.insert("HOMEPATH".to_string(), home_dir.to_string_lossy().to_string());
        }
        
        if let Ok(path) = env::var("PATH") {
            self.system_vars.insert("PATH".to_string(), path);
        }
        
        self.system_vars.insert("CMDCMDLINE".to_string(), 
            env::args().collect::<Vec<_>>().join(" "));
        
        self.system_vars.insert("CMDEXTVERSION".to_string(), "2".to_string());
    }

    fn load_environment_variables(&mut self) {
        for (key, value) in env::vars() {
            if !self.system_vars.contains_key(&key) {
                self.variables.insert(key, value);
            }
        }
    }

    pub fn set(&mut self, name: &str, value: &str) {
        if name == "ERRORLEVEL" {
            self.system_vars.insert(name.to_string(), value.to_string());
        } else {
            self.variables.insert(name.to_string(), value.to_string());
        }
    }

    pub fn get(&self, name: &str) -> Option<String> {
        self.variables.get(name)
            .or_else(|| self.system_vars.get(name))
            .cloned()
    }

    pub fn remove(&mut self, name: &str) {
        self.variables.remove(name);
    }

    pub fn get_all(&self) -> HashMap<String, String> {
        let mut all = self.system_vars.clone();
        all.extend(self.variables.clone());
        all
    }

    pub fn expand_variables(&self, input: &str) -> String {
        let mut result = input.to_string();
        
        for (name, value) in self.get_all() {
            result = result.replace(&format!("%{}%", name), &value);
            result = result.replace(&format!("%{}", name), &value);
            result = result.replace(&format!("!{}!", name), &value);
        }
        
        result = self.expand_special_variables(result);
        
        result = self.expand_arguments(result);
        
        result
    }

    fn expand_special_variables(&self, input: String) -> String {
        let mut result = input;
        
        result = result.replace("%~dp0", &env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string());
        result = result.replace("%~f0", &env::current_exe()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string());
        result = result.replace("%~n0", &env::current_exe()
            .unwrap_or_default()
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string());
        result = result.replace("%~x0", &env::current_exe()
            .unwrap_or_default()
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string());
        
        if result.contains("%DATE%") {
            result = result.replace("%DATE%", &Local::now().format("%m/%d/%Y").to_string());
        }
        if result.contains("%TIME%") {
            result = result.replace("%TIME%", &Local::now().format("%H:%M:%S.%f").to_string());
        }
        if result.contains("%RANDOM%") {
            result = result.replace("%RANDOM%", &rand::random::<u16>().to_string());
        }
        
        result
    }

    fn expand_arguments(&self, input: String) -> String {
        let mut result = input;
        
        for i in 0..=9 {
            let arg_pattern = format!("%{}", i);
            if let Some(value) = self.get(&i.to_string()) {
                result = result.replace(&arg_pattern, &value);
            }
            
            let star_pattern = format!("%*");
            if star_pattern == "%*" && result.contains(&star_pattern) {
                let mut all_args = Vec::new();
                for j in 1..=9 {
                    if let Some(arg) = self.get(&j.to_string()) {
                        all_args.push(arg);
                    }
                }
                result = result.replace(&star_pattern, &all_args.join(" "));
            }
        }
        
        result
    }

    pub fn set_errorlevel(&mut self, level: i32) {
        self.system_vars.insert("ERRORLEVEL".to_string(), level.to_string());
    }

    pub fn get_errorlevel(&self) -> i32 {
        self.system_vars.get("ERRORLEVEL")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    }

    pub fn update_cd(&mut self, path: &str) {
        self.system_vars.insert("CD".to_string(), path.to_string());
        let _ = env::set_current_dir(path);
    }

    pub fn enable_delayed_expansion(&mut self, enabled: bool) {
        self.set("ENABLEDELAYEDEXPANSION", if enabled { "1" } else { "0" });
    }

    pub fn is_delayed_expansion_enabled(&self) -> bool {
        self.get("ENABLEDELAYEDEXPANSION")
            .map(|v| v == "1")
            .unwrap_or(false)
    }
}

use rand;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_and_get_variable() {
        let mut env = Environment::new();
        env.set("TEST", "value");
        assert_eq!(env.get("TEST"), Some("value".to_string()));
    }

    #[test]
    fn test_expand_variables() {
        let mut env = Environment::new();
        env.set("NAME", "World");
        let result = env.expand_variables("Hello %NAME%!");
        assert_eq!(result, "Hello World!");
    }

    #[test]
    fn test_system_variables() {
        let env = Environment::new();
        assert!(env.get("CD").is_some());
        assert!(env.get("DATE").is_some());
        assert!(env.get("TIME").is_some());
    }

    #[test]
    fn test_errorlevel() {
        let mut env = Environment::new();
        env.set_errorlevel(5);
        assert_eq!(env.get_errorlevel(), 5);
        assert_eq!(env.get("ERRORLEVEL"), Some("5".to_string()));
    }
}