use model::Share;
use std::sync::Arc;
use store::Store;
use tauri::{Manager, State};

struct AppState {
    pub store: Arc<Store>,
}

fn get_db_path() -> String {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    let dir = std::path::PathBuf::from(&appdata).join("EasySMB");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("roaming_smb_manager.db")
        .to_string_lossy()
        .to_string()
}

#[tauri::command]
fn get_shares(state: State<'_, AppState>) -> Result<Vec<Share>, String> {
    state.store.get_shares().map_err(|e| e.to_string())
}

#[tauri::command]
fn add_share(state: State<'_, AppState>, share: Share) -> Result<(), String> {
    state.store.add_share(&share).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_share(state: State<'_, AppState>, share: Share) -> Result<(), String> {
    state.store.update_share(&share).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_share(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    state.store.delete_share(&uuid).map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
struct SystemShare {
    drive_letter: char,
    unc_path: String,
}

#[tauri::command]
fn get_system_shares() -> Result<Vec<SystemShare>, String> {
    win_integration::smb::get_mapped_drives()
        .map(|drives| {
            drives
                .into_iter()
                .map(|(letter, path)| SystemShare {
                    drive_letter: letter,
                    unc_path: path,
                })
                .collect()
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn map_share_now(state: State<'_, AppState>, share_id: String) -> Result<String, String> {
    let uuid = uuid::Uuid::parse_str(&share_id).map_err(|e| e.to_string())?;
    let shares = state.store.get_shares().map_err(|e| e.to_string())?;
    let share = shares
        .into_iter()
        .find(|s| s.id == uuid)
        .ok_or_else(|| "Share not found".to_string())?;

    let unc = share.unc_path.clone();
    let dl = share.drive_letter;
    let name = share.name.clone();

    tokio::task::spawn_blocking(move || {
        win_integration::smb::map_drive(&unc, dl, None, None)
            .map(|_| format!("Mapped {} successfully", name))
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
async fn unmap_share_now(state: State<'_, AppState>, share_id: String) -> Result<String, String> {
    let uuid = uuid::Uuid::parse_str(&share_id).map_err(|e| e.to_string())?;
    let shares = state.store.get_shares().map_err(|e| e.to_string())?;
    let share = shares
        .into_iter()
        .find(|s| s.id == uuid)
        .ok_or_else(|| "Share not found".to_string())?;

    if let Some(dl) = share.drive_letter {
        let name = share.name.clone();
        tokio::task::spawn_blocking(move || {
            win_integration::smb::unmap_drive(dl, true)
                .map(|_| format!("Unmapped {} ({}:)", name, dl))
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| format!("Task failed: {}", e))?
    } else {
        Err("No drive letter assigned".to_string())
    }
}

#[tauri::command]
async fn check_share_status(state: State<'_, AppState>, share_id: String) -> Result<bool, String> {
    let uuid = uuid::Uuid::parse_str(&share_id).map_err(|e| e.to_string())?;
    let shares = state.store.get_shares().map_err(|e| e.to_string())?;
    let share = shares
        .into_iter()
        .find(|s| s.id == uuid)
        .ok_or_else(|| "Share not found".to_string())?;

    let unc = share.unc_path.clone();
    tokio::task::spawn_blocking(move || Ok(win_integration::smb::check_reachable(&unc)))
        .await
        .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
async fn refresh_all_shares(app: tauri::AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let store = state.store.clone();

    tokio::task::spawn_blocking(move || {
        let orchestrator = easysmb_core::orchestrator::Orchestrator::new(store)
            .with_notification(move |title, message| {
                use tauri_plugin_notification::NotificationExt;
                let _ = app.notification()
                    .builder()
                    .title(title)
                    .body(message)
                    .show();
            });
        orchestrator.evaluate_shares();

        Ok("Refresh complete".to_string())
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db_path = get_db_path();
    eprintln!("EasySMB: Database at {}", db_path);

    let store = Arc::new(Store::new(&db_path).expect("Failed to init db"));
    let store_for_setup = store.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            store: store.clone(),
        })
        .setup(move |app| {
            let app_handle = app.handle().clone();
            let app_handle_clone_for_orch = app_handle.clone();
            let orchestrator = easysmb_core::orchestrator::Orchestrator::new(store_for_setup)
                .with_notification(move |title, message| {
                    use tauri_plugin_notification::NotificationExt;
                    let _ = app_handle_clone_for_orch.notification()
                        .builder()
                        .title(title)
                        .body(message)
                        .show();
                        
                    let _ = rebuild_tray_menu(&app_handle_clone_for_orch);
                });

            tauri::async_runtime::spawn(async move {
                orchestrator.run().await;
            });

            use tauri_plugin_autostart::ManagerExt;
            let _ = app.autolaunch().enable();

            use tauri::tray::TrayIconBuilder;

            let icon = app.default_window_icon().unwrap().clone();
            
            TrayIconBuilder::with_id("main_tray")
                .icon(icon)
                .tooltip("EasySMB – Running in background")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "refresh" => {
                        let state = app.state::<AppState>();
                        let store = state.store.clone();
                        let app_clone = app.clone();
                        
                        tokio::task::spawn_blocking(move || {
                            let app_for_tray = app_clone.clone();
                            let orchestrator = easysmb_core::orchestrator::Orchestrator::new(store)
                                .with_notification(move |title, message| {
                                    use tauri_plugin_notification::NotificationExt;
                                    let _ = app_clone.notification().builder().title(title).body(message).show();
                                });
                            orchestrator.evaluate_shares();
                            let _ = rebuild_tray_menu(&app_for_tray);
                        });
                    }
                    "quit" => {
                        std::process::exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::DoubleClick { .. } = event {
                        if let Some(win) = tray.app_handle().get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                })
                .build(app)?;
            let _ = rebuild_tray_menu(app.handle());

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_shares,
            add_share,
            update_share,
            delete_share,
            get_system_shares,
            map_share_now,
            unmap_share_now,
            check_share_status,
            refresh_all_shares,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn rebuild_tray_menu(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder, PredefinedMenuItem};
    use tauri::Manager;
    
    let show = MenuItemBuilder::with_id("show", "Open Dashboard").build(app)?;
    let refresh = MenuItemBuilder::with_id("refresh", "Refresh Mappings Now").build(app)?;
    let separator1 = PredefinedMenuItem::separator(app)?;
    
    let state = app.state::<AppState>();
    
    let mut mapped_items = Vec::new();
    if let Ok(shares) = state.store.get_shares() {
        if shares.is_empty() {
             mapped_items.push(MenuItemBuilder::with_id("empty", "No shares configured").enabled(false).build(app)?);
        } else {
            for share in shares {
                let mapped = if let Some(dl) = share.drive_letter {
                    win_integration::smb::is_drive_mapped(dl)
                } else {
                    false
                };
                let status_text = if mapped { "✓ Mapped" } else { "✗ Unmapped" };
                let letter_text = if let Some(dl) = share.drive_letter { format!("{}:", dl) } else { "[No Drive]".to_string() };
                let label = format!("{} {} - {}", letter_text, share.name, status_text);
                
                mapped_items.push(MenuItemBuilder::with_id(format!("share_{}", share.id), label).enabled(false).build(app)?);
            }
        }
    } else {
        mapped_items.push(MenuItemBuilder::with_id("err", "Error loading shares").enabled(false).build(app)?);
    }
    
    let mut status_submenu = SubmenuBuilder::new(app, "SMB Drives Status");
    for item in mapped_items {
        status_submenu = status_submenu.item(&item);
    }
    let status_submenu_built = status_submenu.build()?;

    let separator2 = PredefinedMenuItem::separator(app)?;
    let quit = MenuItemBuilder::with_id("quit", "Quit EasySMB").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[&show, &refresh, &separator1, &status_submenu_built, &separator2, &quit])
        .build()?;

    if let Some(tray) = app.tray_by_id("main_tray") {
        let _ = tray.set_menu(Some(menu));
    }
    Ok(())
}
