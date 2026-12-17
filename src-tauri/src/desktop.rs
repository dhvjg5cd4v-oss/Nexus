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
#[tauri::command]
fn snapshot(state: tauri::State<Shared>) -> Result<serde_json::Value, String> {
    let app = state.lock().unwrap();
    Ok(
        serde_json::json!({"progress":app.progress,"paused":app.paused,"config":app.config,"status":app.status,"logs":app.db.recent().map_err(|_|"Erro de leitura")?}),
    )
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
    Ok(goal)
}
#[tauri::command]
fn save(state: tauri::State<Shared>, config: Config) -> Result<(), String> {
    let mut app = state.lock().unwrap();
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
async fn compact(app: tauri::AppHandle) -> Result<(), String> {
    let window = match app.get_webview_window("progress") {
        Some(window) => window,
        None => tauri::WebviewWindowBuilder::new(
            &app,
            "progress",
            tauri::WebviewUrl::App("index.html".into()),
        )
        .title("Nexus • Progresso")
        .inner_size(396., 520.)
        .min_inner_size(340., 320.)
        .always_on_top(true)
        .build()
        .map_err(|_| "Falha ao criar a janela")?,
    };
    window
        .show()
        .and_then(|_| window.unminimize())
        .and_then(|_| window.set_focus())
        .map_err(|_| "Falha ao exibir a janela".into())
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
                progress: Default::default(),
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
                if window.label() == "main" && window.hide().is_ok() {
                    api.prevent_close()
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            snapshot, save, pause, compact, set_goal
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar Nexus")
}
