mod hud;
use nexus::{
    lcu::{monitor, Shared, State},
    progress::{Goal, QUEUES},
    storage::Store,
    Config,
};
use std::sync::{Arc, Mutex};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};
use tauri_plugin_notification::NotificationExt;
#[tauri::command]
async fn player_search(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Shared>,
    query: nexus::lcu::search::Query,
) -> Result<serde_json::Value, String> {
    if window.label() != "main" {
        return Err("Pesquisa indisponível nesta janela.".into());
    }
    nexus::lcu::search::request(state.inner(), query).await
}
#[tauri::command]
fn snapshot(
    handle: tauri::AppHandle,
    state: tauri::State<Shared>,
    seen: Option<u64>,
    profile: Option<i64>,
    log_id: Option<i64>,
    dashboard: bool,
) -> Result<serde_json::Value, String> {
    let mut result = state
        .lock()
        .unwrap()
        .snapshot(seen, profile, log_id, dashboard)
        .map_err(|_| "Erro de leitura")?;
    result["hud"] = hud::info(&handle);
    Ok(result)
}
#[tauri::command]
fn set_goal(
    state: tauri::State<Shared>,
    name: String,
    index: usize,
    target: Option<i64>,
    gain: i64,
) -> Result<Option<Goal>, String> {
    let mut app = state.lock().unwrap();
    if app.paused
        || !app.status.online
        || app.progress.account.is_empty()
        || app.progress.name != name
    {
        return Err("Confira a conta conectada.".into());
    }
    let (qid, _) = *QUEUES.get(index).ok_or("Fila desconhecida")?;
    let q = app.progress.queues.get(index).ok_or("Fila indisponível")?;
    let goal = if let Some(target) = target {
        let current = q.points.ok_or("Elo indisponível")?;
        if target <= current {
            return Err("Escolha uma meta acima do elo atual.".into());
        }
        let start = q
            .goal
            .filter(|g| g.target == target)
            .map(|g| g.start)
            .unwrap_or(current);
        Some(Goal {
            target,
            gain,
            start,
        })
    } else {
        None
    };
    app.db
        .save_goal(&app.progress.account, qid, goal)
        .map_err(|_| "Não foi possível salvar a meta.")?;
    app.progress.queues[index].goal = goal;
    app.revision = app.revision.wrapping_add(1);
    Ok(goal)
}
#[tauri::command]
fn save(state: tauri::State<Shared>, config: Config) -> Result<(), String> {
    let mut app = state.lock().unwrap();
    if config.profile_id != app.config.profile_id {
        return Err("O perfil mudou. Confira a conta ativa.".into());
    }
    app.db.save(&config).map_err(|_| "Erro ao salvar")?;
    app.config = config;
    Ok(())
}
#[tauri::command]
fn pause(state: tauri::State<Shared>, value: bool) {
    let mut app = state.lock().unwrap();
    app.paused = value;
}
#[tauri::command]
fn test_notification(app: tauri::AppHandle) -> Result<(), String> {
    app.notification()
        .builder()
        .title("Nexus")
        .body("Teste de notificações do Windows.")
        .show()
        .map_err(|_| "Não foi possível enviar a notificação.".into())
}
pub fn start() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db = Store::open(&dir.join("nexus.db"))?;
            let config = db.load()?;
            let (notices, mut rx) = tokio::sync::mpsc::channel::<&'static str>(8);
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while let Some(message) = rx.recv().await {
                    let _ = handle
                        .notification()
                        .builder()
                        .title("Nexus")
                        .body(message)
                        .show();
                }
            });
            let shared = Arc::new(Mutex::new(State {
                search: None,
                revision: 0,
                notices,
                paused: false,
                config,
                db,
                status: Default::default(),
                progress: Default::default(),
            }));
            app.manage(shared.clone());
            hud::setup(app.handle(), shared.clone())?;
            tauri::async_runtime::spawn(monitor(shared));
            let open = MenuItem::with_id(app, "open", "Abrir Nexus", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            let overlay = MenuItem::with_id(
                app,
                "overlay",
                "Mostrar ou ocultar overlay",
                true,
                None::<&str>,
            )?;
            let center =
                MenuItem::with_id(app, "center", "Centralizar overlay", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &overlay, &center, &quit])?;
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
                    "overlay" => hud::toggle_overlay(app),
                    "center" => {
                        let _ = hud::center_overlay(app.clone());
                    }
                    "quit" => app.exit(0),
                    _ => (),
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if nexus::overlay::slot(window.label()).is_some() {
                    api.prevent_close();
                    hud::toggle_overlay(window.app_handle());
                } else if window.label() == "main" && window.hide().is_ok() {
                    api.prevent_close()
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            player_search,
            test_notification,
            snapshot,
            save,
            pause,
            hud::compact,
            hud::restore_layout,
            hud::export_overlay,
            hud::center_overlay,
            hud::drag_overlay,
            hud::fit_overlay,
            hud::overlay_demo,
            set_goal
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar Nexus")
}
