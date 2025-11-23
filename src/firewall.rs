use anyhow::{Context, Result};
use windows::{
    core::*,
    Win32::Foundation::{S_OK, VARIANT_BOOL},
    Win32::NetworkManagement::WindowsFirewall::*,
    Win32::System::Com::*,
    Win32::System::Ole::*,
    Win32::System::Variant::*,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedApp {
    pub rule_name: String,
    pub program_path: String,
}

struct ComGuard;

impl ComGuard {
    fn new() -> Result<Self> {
        unsafe {
            // Initialize COM. Ignore error if already initialized.
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            Ok(Self)
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

fn get_policy() -> Result<INetFwPolicy2> {
    unsafe {
        CoCreateInstance(&NetFwPolicy2, None, CLSCTX_ALL)
            .map_err(|e| anyhow::anyhow!("Failed to create firewall policy: {}", e))
    }
}

pub fn block_executable(path: &Path) -> Result<()> {
    let _com = ComGuard::new()?;
    let path_str = path.to_string_lossy().to_string();
    let rule_name_out = format!("RustWall: {}", path_str);
    let rule_name_in = format!("RustWall: {} (Inbound)", path_str);

    unsafe {
        let policy = get_policy()?;
        let rules = policy.Rules()?;

        // Helper to create and add rule
        let add_rule = |name: &str, direction: NET_FW_RULE_DIRECTION| -> Result<()> {
            // Remove existing rule first to avoid duplicates or errors
            let _ = rules.Remove(&BSTR::from(name));

            let rule: INetFwRule = CoCreateInstance(&NetFwRule, None, CLSCTX_ALL)?;
            rule.SetName(&BSTR::from(name))?;
            rule.SetApplicationName(&BSTR::from(&path_str))?;
            rule.SetAction(NET_FW_ACTION_BLOCK)?;
            rule.SetDirection(direction)?;
            rule.SetEnabled(VARIANT_BOOL::from(true))?;
            
            rules.Add(&rule)?;
            Ok(())
        };

        add_rule(&rule_name_out, NET_FW_RULE_DIR_OUT)?;
        add_rule(&rule_name_in, NET_FW_RULE_DIR_IN)?;
    }
    
    Ok(())
}

pub fn unblock_executable(rule_name: &str) -> Result<()> {
    let _com = ComGuard::new()?;
    unsafe {
        let policy = get_policy()?;
        let rules = policy.Rules()?;
        rules.Remove(&BSTR::from(rule_name))
            .map_err(|e| anyhow::anyhow!("Failed to remove rule: {}", e))?;
    }
    Ok(())
}

pub fn sync_from_firewall() -> Result<Vec<BlockedApp>> {
    let _com = ComGuard::new()?;
    let mut apps = Vec::new();
    
    unsafe {
        let policy = get_policy()?;
        let rules = policy.Rules()?;
        
        let new_enum = rules._NewEnum()?;
        let enum_variant: IEnumVARIANT = new_enum.cast()?;
        
        let mut fetched = 0;
        let mut buffer: [VARIANT; 10] = Default::default();
        
        loop {
            // Next(rgvar, pceltfetched) - windows crate infers count from slice
            let hr = enum_variant.Next(&mut buffer, &mut fetched);
            
            if hr.is_err() || fetched == 0 {
                break;
            }
            
            for i in 0..fetched as usize {
                let variant = &buffer[i];
                let variant_val = &variant.Anonymous.Anonymous;
                
                if variant_val.vt == VT_DISPATCH {
                     let dispatch_opt = &variant_val.Anonymous.pdispVal;
                     // pdispVal is ManuallyDrop<Option<IDispatch>>
                     if let Some(dispatch) = dispatch_opt.as_ref() {
                         if let Ok(rule) = dispatch.cast::<INetFwRule>() {
                             if let Ok(name) = rule.Name() {
                                 let name_str = name.to_string();
                                 if name_str.starts_with("RustWall") {
                                     let app_path = rule.ApplicationName().map(|s| s.to_string()).unwrap_or_default();
                                     apps.push(BlockedApp {
                                         rule_name: name_str,
                                         program_path: app_path,
                                     });
                                 }
                             }
                         }
                     }
                }
                // Clear the variant to release the reference
                let _ = VariantClear(&mut buffer[i] as *mut _);
            }
            
            if hr != S_OK {
                break;
            }
        }
    }
    
    Ok(apps)
}


