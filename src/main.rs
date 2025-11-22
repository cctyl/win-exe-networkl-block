#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // Hide console window on release

mod firewall;
mod utils;
mod storage;

use eframe::egui;
// use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::collections::HashSet;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([600.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Win 防火墙管理器",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc)))),
    )
}

struct MyApp {
    blocked_apps: Arc<Mutex<Vec<firewall::BlockedApp>>>,
    status_message: Arc<Mutex<String>>,
    is_scanning: bool,
    storage: Arc<storage::Storage>,
    selected_rules: HashSet<String>,
}

impl MyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::setup_custom_fonts(&cc.egui_ctx);
        
        let storage = Arc::new(storage::Storage::new().unwrap_or_else(|_| {
            eprintln!("Failed to initialize storage");
            std::process::exit(1);
        }));
        
        // Load from local storage
        let initial_apps = storage.load()
            .unwrap_or_default()
            .into_iter()
            .map(|r| firewall::BlockedApp {
                rule_name: r.rule_name,
                program_path: r.program_path,
            })
            .collect();
        
        let app = Self {
            blocked_apps: Arc::new(Mutex::new(initial_apps)),
            status_message: Arc::new(Mutex::new("就绪".to_owned())),
            is_scanning: false,
            storage,
            selected_rules: HashSet::new(),
        };
        app
    }

fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Install my own font (maybe supporting non-latin characters).
    // .ttf and .otf files supported.
    // Windows usually has "msyh.ttc" (Microsoft YaHei) or "simhei.ttf".
    // Let's try to load "msyh.ttc" from the system fonts folder.
    
    let font_path = "C:\\Windows\\Fonts\\msyh.ttc";
    
    if let Ok(font_data) = std::fs::read(font_path) {
        fonts.font_data.insert(
            "my_font".to_owned(),
            egui::FontData::from_owned(font_data).tweak(
                egui::FontTweak {
                    scale: 1.2, // Make it a bit bigger
                    ..Default::default()
                }
            ),
        );

        // Put my font first (highest priority) for proportional text:
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "my_font".to_owned());

        // Put my font as last fallback for monospace:
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .push("my_font".to_owned());

        ctx.set_fonts(fonts);
    } else {
        eprintln!("Failed to load font: {}", font_path);
        // Fallback to simhei if msyh fails
        let font_path_fallback = "C:\\Windows\\Fonts\\simhei.ttf";
        if let Ok(font_data) = std::fs::read(font_path_fallback) {
             fonts.font_data.insert(
                "my_font".to_owned(),
                egui::FontData::from_owned(font_data),
            );
            fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "my_font".to_owned());
            fonts.families.entry(egui::FontFamily::Monospace).or_default().push("my_font".to_owned());
            ctx.set_fonts(fonts);
        }
    }
}

    fn refresh_list(&self) {
        // Just reload from local storage - fast!
        if let Ok(stored_rules) = self.storage.load() {
            let apps: Vec<firewall::BlockedApp> = stored_rules
                .into_iter()
                .map(|r| firewall::BlockedApp {
                    rule_name: r.rule_name,
                    program_path: r.program_path,
                })
                .collect();
            *self.blocked_apps.lock().unwrap() = apps;
        }
    }

    fn sync_from_firewall(&self, ctx: &egui::Context) {
        let apps_clone = self.blocked_apps.clone();
        let status_clone = self.status_message.clone();
        let storage_clone = self.storage.clone();
        let ctx_clone = ctx.clone();
        
        *self.status_message.lock().unwrap() = "正在从防火墙同步...".to_string();
        
        thread::spawn(move || {
            match firewall::sync_from_firewall() {
                Ok(firewall_apps) => {
                    eprintln!("Synced {} rules from firewall", firewall_apps.len());
                    
                    // Update storage with actual firewall rules
                    let stored_rules: Vec<storage::StoredRule> = firewall_apps
                        .iter()
                        .map(|app| storage::StoredRule {
                            rule_name: app.rule_name.clone(),
                            program_path: app.program_path.clone(),
                        })
                        .collect();
                    
                    match storage_clone.save(&stored_rules) {
                        Ok(_) => {
                            eprintln!("Successfully saved {} rules to storage", stored_rules.len());
                            *apps_clone.lock().unwrap() = firewall_apps;
                            *status_clone.lock().unwrap() = format!("同步完成 (共 {} 条规则)", stored_rules.len());
                        }
                        Err(e) => {
                            eprintln!("Failed to save synced rules: {}", e);
                            *status_clone.lock().unwrap() = format!("保存失败: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Sync from firewall failed: {}", e);
                    *status_clone.lock().unwrap() = format!("同步失败: {}", e);
                }
            }
            ctx_clone.request_repaint();
        });
    }

    fn block_directory(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            *self.status_message.lock().unwrap() = format!("正在扫描: {:?}", path);
            self.is_scanning = true;
            
            let apps_clone = self.blocked_apps.clone();
            let status_clone = self.status_message.clone();
            let storage_clone = self.storage.clone();
            let ctx_clone = ctx.clone();
            
            thread::spawn(move || {
                let exes = utils::scan_directory(&path);
                *status_clone.lock().unwrap() = format!("正在阻止 {} 个程序...", exes.len());
                
                for exe in exes {
                    let exe_str = exe.to_string_lossy().to_string();
                    if let Ok(_) = firewall::block_executable(&exe) {
                        // Add to storage - both outbound and inbound rules
                        let rule_name = format!("RustWall: {}", exe_str);
                        let _ = storage_clone.add_rule(rule_name.clone(), exe_str.clone());
                        
                        let rule_name_inbound = format!("RustWall: {} (Inbound)", exe_str);
                        let _ = storage_clone.add_rule(rule_name_inbound, exe_str);
                    }
                }
                
                // Refresh list from storage
                if let Ok(stored_rules) = storage_clone.load() {
                    let apps: Vec<firewall::BlockedApp> = stored_rules
                        .into_iter()
                        .map(|r| firewall::BlockedApp {
                            rule_name: r.rule_name,
                            program_path: r.program_path,
                        })
                        .collect();
                    *apps_clone.lock().unwrap() = apps;
                }
                
                *status_clone.lock().unwrap() = "阻止操作完成".to_string();
                ctx_clone.request_repaint();
            });
        }
    }
    
    fn unblock_app(&mut self, rule_name: String, ctx: &egui::Context) {
        let apps_clone = self.blocked_apps.clone();
        let status_clone = self.status_message.clone();
        let storage_clone = self.storage.clone();
        let ctx_clone = ctx.clone();
        
        *self.status_message.lock().unwrap() = format!("正在解除阻止: {}", rule_name);
        
        thread::spawn(move || {
            match firewall::unblock_executable(&rule_name) {
                Ok(_) => {
                    // Remove from storage
                    let _ = storage_clone.remove_rule(&rule_name);
                    
                    // Also remove the paired rule
                    if rule_name.ends_with(" (Inbound)") {
                        let base_name = rule_name.trim_end_matches(" (Inbound)");
                        let _ = storage_clone.remove_rule(base_name);
                    } else {
                        let inbound_name = format!("{} (Inbound)", rule_name);
                        let _ = storage_clone.remove_rule(&inbound_name);
                    }
                    
                    *status_clone.lock().unwrap() = format!("已解除阻止: {}", rule_name);
                    
                    // Refresh list from storage
                    if let Ok(stored_rules) = storage_clone.load() {
                        let apps: Vec<firewall::BlockedApp> = stored_rules
                            .into_iter()
                            .map(|r| firewall::BlockedApp {
                                rule_name: r.rule_name,
                                program_path: r.program_path,
                            })
                            .collect();
                        *apps_clone.lock().unwrap() = apps;
                    }
                }
                Err(e) => {
                    *status_clone.lock().unwrap() = format!("解除阻止失败: {} - {}", rule_name, e);
                }
            }
            ctx_clone.request_repaint();
        });
    }
    
    fn unblock_selected(&mut self, ctx: &egui::Context) {
        if self.selected_rules.is_empty() {
            *self.status_message.lock().unwrap() = "未选择任何规则".to_string();
            return;
        }
        
        let rules_to_unblock: Vec<String> = self.selected_rules.iter().cloned().collect();
        let count = rules_to_unblock.len();
        
        let apps_clone = self.blocked_apps.clone();
        let status_clone = self.status_message.clone();
        let storage_clone = self.storage.clone();
        let ctx_clone = ctx.clone();
        
        *self.status_message.lock().unwrap() = format!("正在解除阻止 {} 条规则...", count);
        
        // Clear selection
        self.selected_rules.clear();
        
        thread::spawn(move || {
            let mut success_count = 0;
            let mut fail_count = 0;
            
            for rule_name in rules_to_unblock {
                match firewall::unblock_executable(&rule_name) {
                    Ok(_) => {
                        success_count += 1;
                        // Remove from storage
                        let _ = storage_clone.remove_rule(&rule_name);
                        
                        // Also remove the paired rule
                        if rule_name.ends_with(" (Inbound)") {
                            let base_name = rule_name.trim_end_matches(" (Inbound)");
                            let _ = storage_clone.remove_rule(base_name);
                        } else {
                            let inbound_name = format!("{} (Inbound)", rule_name);
                            let _ = storage_clone.remove_rule(&inbound_name);
                        }
                    }
                    Err(e) => {
                        fail_count += 1;
                        eprintln!("Failed to unblock {}: {}", rule_name, e);
                    }
                }
            }
            
            // Refresh list from storage
            if let Ok(stored_rules) = storage_clone.load() {
                let apps: Vec<firewall::BlockedApp> = stored_rules
                    .into_iter()
                    .map(|r| firewall::BlockedApp {
                        rule_name: r.rule_name,
                        program_path: r.program_path,
                    })
                    .collect();
                *apps_clone.lock().unwrap() = apps;
            }
            
            *status_clone.lock().unwrap() = format!(
                "批量解除完成: 成功 {} 条, 失败 {} 条",
                success_count, fail_count
            );
            ctx_clone.request_repaint();
        });
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Windows 防火墙管理器");
            
            ui.horizontal(|ui| {
                if ui.button("选择目录并阻止").clicked() {
                    self.block_directory(ctx);
                }
                if ui.button("刷新列表").clicked() {
                    self.refresh_list();
                }
                if ui.button("从防火墙同步").clicked() {
                    self.sync_from_firewall(ctx);
                }
            });
            
            ui.separator();
            
            let status = self.status_message.lock().unwrap().clone();
            ui.label(&status);
            
            ui.separator();
            
            ui.horizontal(|ui| {
                ui.heading("已阻止的程序");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("批量解除阻止").clicked() {
                        self.unblock_selected(ctx);
                    }
                    if ui.button("全选").clicked() {
                        let apps = self.blocked_apps.lock().unwrap();
                        for app in apps.iter() {
                            self.selected_rules.insert(app.rule_name.clone());
                        }
                    }
                    if ui.button("取消全选").clicked() {
                        self.selected_rules.clear();
                    }
                });
            });
            
            let apps = self.blocked_apps.lock().unwrap().clone();
            
            egui::ScrollArea::vertical().show(ui, |ui| {
                if apps.is_empty() {
                    ui.label("未发现已阻止的程序 (带有 'RustWall' 前缀)。");
                } else {
                    for app in apps {
                        ui.horizontal(|ui| {
                            // Checkbox
                            let mut is_selected = self.selected_rules.contains(&app.rule_name);
                            if ui.checkbox(&mut is_selected, "").changed() {
                                if is_selected {
                                    self.selected_rules.insert(app.rule_name.clone());
                                } else {
                                    self.selected_rules.remove(&app.rule_name);
                                }
                            }
                            
                            if ui.button("解除阻止").clicked() {
                                self.unblock_app(app.rule_name.clone(), ctx);
                            }
                            
                            // Determine direction based on rule name
                            let direction = if app.rule_name.ends_with(" (Inbound)") {
                                "[入站]"
                            } else {
                                "[出站]"
                            };
                            
                            ui.label(format!("{} {} - {}", direction, app.program_path, app.rule_name));
                        });
                    }
                }
            });
        });
    }
}
