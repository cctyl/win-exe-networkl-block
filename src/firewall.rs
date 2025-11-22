use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;
use std::os::windows::process::CommandExt;
use serde::{Deserialize, Serialize};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedApp {
    pub rule_name: String,
    pub program_path: String,
}

pub fn block_executable(path: &Path) -> Result<()> {
    let path_str = path.to_string_lossy();
    // let filename = path.file_name().unwrap_or_default().to_string_lossy();
    // Create a unique rule name to avoid conflicts and easily identify our rules
    // Using a hash or just path is fine, but let's stick to a prefix.
    // PowerShell script used "Block Outbound: $ExePath".
    // Let's use "RustWall: $ExePath" to be distinct but readable.
    let rule_name = format!("RustWall: {}", path_str);

    // We need to block both Inbound and Outbound? 
    // Requirement says "阻止出站入站" (Block outbound and inbound).
    
    // Outbound
    run_powershell(&format!(
        "New-NetFirewallRule -DisplayName '{}' -Direction Outbound -Program '{}' -Action Block -Enabled True -Profile Any -Description 'Blocked by RustWall'",
        rule_name, path_str
    ))?;

    // Inbound
    // Note: Windows Firewall usually allows inbound by default only if there's a rule, 
    // but blocking explicitly is safer if "Allow" rules exist.
    // However, usually "Block" takes precedence.
    // Let's use the same name? No, rule names must be unique? 
    // Actually DisplayName can be same, but Name (ID) is unique. 
    // New-NetFirewallRule auto-generates Name if not specified.
    // But for management, it's easier if we have distinct names or just filter by DisplayName.
    // Let's append " (Inbound)" for the inbound rule to be safe and clear.
    
    let rule_name_in = format!("RustWall: {} (Inbound)", path_str);
    run_powershell(&format!(
        "New-NetFirewallRule -DisplayName '{}' -Direction Inbound -Program '{}' -Action Block -Enabled True -Profile Any -Description 'Blocked by RustWall'",
        rule_name_in, path_str
    ))?;

    Ok(())
}

pub fn unblock_executable(rule_name: &str) -> Result<()> {
    // Just delete the specified rule, don't auto-delete the paired rule
    // This prevents issues when batch deleting both inbound and outbound rules
    
    // Escape single quotes in the rule name for PowerShell
    let escaped_name = rule_name.replace("'", "''");
    
    // Delete the specified rule
    if delete_rule(&escaped_name)? {
        Ok(())
    } else {
        Err(anyhow::anyhow!("未找到匹配的防火墙规则"))
    }
}

fn delete_rule(rule_name: &str) -> Result<bool> {
    // First check if the rule exists
    let check_cmd = format!(
        "if (Get-NetFirewallRule -DisplayName '{}' -ErrorAction SilentlyContinue) {{ Write-Output 'EXISTS' }}",
        rule_name
    );
    
    let check_output = run_powershell_output(&check_cmd)?;
    
    if !check_output.trim().contains("EXISTS") {
        // Rule doesn't exist, return false but don't error
        return Ok(false);
    }
    
    // Rule exists, try to delete it
    let delete_cmd = format!(
        "Remove-NetFirewallRule -DisplayName '{}'",
        rule_name
    );
    
    run_powershell(&delete_cmd)?;
    Ok(true)
}

pub fn list_blocked_apps() -> Result<Vec<BlockedApp>> {
    // Get rules starting with "RustWall:"
    // We output as JSON for easy parsing
    let ps_script = "Get-NetFirewallRule -DisplayName 'RustWall:*' | Select-Object DisplayName, @{Name='Program';Expression={(Get-NetFirewallApplicationFilter -AssociatedNetFirewallRule $_).Program}} | ConvertTo-Json";
    
    let output = run_powershell_output(ps_script)?;
    
    // If empty, PowerShell might return nothing or "[]" or null.
    if output.trim().is_empty() {
        return Ok(Vec::new());
    }

    // Parse JSON. 
    // Since we didn't add `serde` and `serde_json` to Cargo.toml yet, 
    // I should probably add them or do manual parsing.
    // Wait, I forgot serde. 
    // Manual parsing for simple JSON is painful. 
    // Let's add serde to Cargo.toml in the next step or use string manipulation if simple.
    // Actually, let's just use string manipulation for now to avoid recompiling dependencies if possible,
    // but `serde` is standard. 
    // Let's stick to string parsing for now to be lightweight as requested ("怎么简单怎么来").
    // Or better, just use a simpler format from PowerShell.
    
    // Force UTF-8 output to avoid encoding issues
    let ps_script_simple = "
        [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
        Get-NetFirewallRule -DisplayName 'RustWall*' | ForEach-Object { $_.DisplayName + '|' + (Get-NetFirewallApplicationFilter -AssociatedNetFirewallRule $_).Program }
    ";
    let output = run_powershell_output(ps_script_simple)?;
    
    let mut apps = Vec::new();
    for line in output.lines() {
        if let Some((name, path)) = line.split_once('|') {
            apps.push(BlockedApp {
                rule_name: name.trim().to_string(),
                program_path: path.trim().to_string(),
            });
        }
    }
    
    Ok(apps)
}

pub fn sync_from_firewall() -> Result<Vec<BlockedApp>> {
    // This function reads the actual firewall rules
    // It's the same as list_blocked_apps but explicitly named for clarity
    list_blocked_apps()
}

fn run_powershell(cmd: &str) -> Result<()> {
    let status = Command::new("powershell")
        .args(["-NoProfile", "-Command", cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("Failed to execute PowerShell command")?;

    if status.success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("PowerShell command failed"))
    }
}

fn run_powershell_output(cmd: &str) -> Result<String> {
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .context("Failed to execute PowerShell command")?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(anyhow::anyhow!("PowerShell command failed: {}", stderr))
    }
}
