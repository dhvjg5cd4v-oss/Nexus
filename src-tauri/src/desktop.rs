use nexus::{
    lcu::{monitor, Shared, State},
    storage::Store,
    Config,
};
use std::sync::{Arc, Mutex};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};
#[tauri::command]
fn snapshot(state: tauri::State<Shared>) -> Result<serde_json::Value, String> {
    let app = state.lock().unwrap();
    Ok(
        serde_json::json!({"config":app.config,"status":app.status,"logs":app.db.recent().map_err(|_|"Erro de leitura")?}),
    )
}
#[tauri::command]
fn save(state: tauri::State<Shared>, config: Config) -> Result<(), String> {
    let mut app = state.lock().unwrap();
    app.db.save(&config).map_err(|_| "Erro ao salvar")?;
    app.config = config;
    Ok(())
}
#[tauri::command]
fn apply(state: tauri::State<Shared>, champ: u32, id: u32) -> Result<(), String> {
    let mut app = state.lock().unwrap();
    if app.paused
        || app.apply.is_some()
        || app.status.version.is_empty()
        || app.config.reviewed != app.status.version
        || app.status.phase != "ChampSelect"
        || app.status.champion != champ
    {
        return Err("Seleção indisponível".into());
    }
    let game = app.status.game.ok_or("Partida não identificada")?;
    app.apply = Some((game, champ, id));
    Ok(())
}
#[tauri::command]
fn pause(state: tauri::State<Shared>, value: bool) {
    let mut app = state.lock().unwrap();
    app.paused = value;
    app.apply = None;
}
pub fn start() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db = Store::open(&dir.join("nexus.db"))?;
            let config = db.load()?;
            let shared = Arc::new(Mutex::new(State {
                paused: false,
                config,
                db,
                status: Default::default(),
                apply: None,
            }));
            app.manage(shared.clone());
            tauri::async_runtime::spawn(monitor(shared));
            let open = MenuItem::with_id(app, "open", "Abrir Nexus", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => (),
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.hide().is_ok() {
                    api.prevent_close()
                }
            }
        })
        .invoke_handler(tauri::generate_handler![snapshot, save, apply, pause])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar Nexus")
}
