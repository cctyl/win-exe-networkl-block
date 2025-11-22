use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredRule {
    pub rule_name: String,
    pub program_path: String,
}

pub struct Storage {
    file_path: PathBuf,
}

impl Storage {
    pub fn new() -> Result<Self> {
        // Store in the same directory as the executable
        let exe_path = std::env::current_exe()?;
        let exe_dir = exe_path.parent().unwrap_or(std::path::Path::new("."));
        let file_path = exe_dir.join("firewall_rules.json");
        
        Ok(Self { file_path })
    }

    pub fn load(&self) -> Result<Vec<StoredRule>> {
        if !self.file_path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&self.file_path)?;
        let rules: Vec<StoredRule> = serde_json::from_str(&content)?;
        Ok(rules)
    }

    pub fn save(&self, rules: &[StoredRule]) -> Result<()> {
        let content = serde_json::to_string_pretty(rules)?;
        fs::write(&self.file_path, content)?;
        Ok(())
    }

    pub fn add_rule(&self, rule_name: String, program_path: String) -> Result<()> {
        let mut rules = self.load()?;
        
        // Check if already exists
        if !rules.iter().any(|r| r.rule_name == rule_name) {
            rules.push(StoredRule {
                rule_name,
                program_path,
            });
            self.save(&rules)?;
        }
        
        Ok(())
    }

    pub fn remove_rule(&self, rule_name: &str) -> Result<()> {
        let mut rules = self.load()?;
        rules.retain(|r| r.rule_name != rule_name);
        self.save(&rules)?;
        Ok(())
    }

    pub fn clear(&self) -> Result<()> {
        self.save(&[])?;
        Ok(())
    }
}
