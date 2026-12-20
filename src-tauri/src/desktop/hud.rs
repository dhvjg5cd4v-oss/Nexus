use nexus::{
    lcu::Shared,
    overlay::{slot, Options, Visibility, WIDGETS},
};
use std::collections::HashMap;
use tauri::{WebviewUrl, WebviewWindowBuilder};
type Positions = Vec<Option<(i32, i32)>>;
use serde_json::{json, Value};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Mutex,
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Default)]
pub struct Control {
    pub shortcut: bool,
    toggle: AtomicBool,
    visible: AtomicBool,
    demo: Mutex<String>,
    restore: Mutex<Option<Positions>>,
}

pub fn toggle_overlay(app: &AppHandle) {
    app.state::<Control>().toggle.fetch_xor(true, Relaxed);
}

pub fn info(app: &AppHandle) -> Value {
    let ctl = app.state::<Control>();
    json!({"shortcut":ctl.shortcut,"visible":ctl.visible.load(Relaxed)})
}

#[tauri::command]
pub fn compact(app: AppHandle) {
    toggle_overlay(&app);
}
#[tauri::command]
pub fn overlay_demo(app: AppHandle, phase: String) {
    *app.state::<Control>().demo.lock().unwrap() = phase;
}
#[tauri::command]
pub fn center_overlay(app: AppHandle) -> Result<(), String> {
    *app.state::<Control>().restore.lock().unwrap() = Some(vec![]);
    Ok(())
}

#[tauri::command]
pub fn restore_layout(
    window: WebviewWindow,
    app: AppHandle,
    positions: Vec<Option<(i32, i32)>>,
) -> Result<(), String> {
    if window.label() != "main" || positions.len() > WIDGETS.len() + 1 {
        return Err("Layout inválido".into());
    }
    *app.state::<Control>().restore.lock().unwrap() = Some(positions);
    Ok(())
}
#[tauri::command]
pub fn export_overlay(
    window: WebviewWindow,
    app: AppHandle,
    options: Options,
) -> Result<String, String> {
    use std::io::Write;
    if window.label() != "main" {
        return Err("Janela inválida".into());
    }
    let positions = {
        let shared = app.state::<Shared>();
        let state = shared.lock().unwrap();
        (1..=WIDGETS.len() + 1)
            .map(|id| state.db.widget_position(id).unwrap_or_default())
            .collect::<Positions>()
    };
    let bytes = serde_json::to_vec_pretty(
        &json!({"format":"nexus-overlay-1","options":options,"positions":positions}),
    )
    .map_err(|_| "Configuração inválida")?;
    let dir = app
        .path()
        .download_dir()
        .map_err(|_| "Pasta Downloads indisponível")?;
    for i in 0..1000 {
        let name = format!("Nexus-overlay-{i}.json");
        match std::fs::File::create_new(dir.join(&name)) {
            Ok(mut file) => {
                file.write_all(&bytes)
                    .map_err(|_| "Erro ao gravar arquivo")?;
                return Ok(name);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => break,
        }
    }
    Err("Não foi possível salvar em Downloads.".into())
}
#[tauri::command]
pub fn drag_overlay(window: WebviewWindow, state: tauri::State<Shared>) {
    if slot(window.label()).is_some() && state.lock().unwrap().config.overlay.movable() {
        let _ = window.start_dragging();
    }
}
#[tauri::command]
pub fn fit_overlay(
    window: WebviewWindow,
    app: AppHandle,
    height: u32,
    streamer: bool,
) -> Result<(), String> {
    if slot(window.label()).is_none() || !app.state::<Control>().visible.load(Relaxed) {
        return Ok(());
    }
    let opts = app.state::<Shared>().lock().unwrap().config.overlay.clone();
    if opts.streamer != streamer || !opts.panels().iter().any(|p| p.0 == window.label()) {
        return Ok(());
    }
    let size = LogicalSize::new(
        opts.width.clamp(280, 520) as f64,
        height.clamp(24, 1000) as f64,
    );
    if window.inner_size().ok() != Some(size.to_physical(window.scale_factor().unwrap_or(1.0))) {
        window.set_size(size).map_err(|_| "Falha ao dimensionar")?;
    }
    if !window.is_visible().unwrap_or(false) {
        window.show().map_err(|_| "Falha ao exibir")?;
    }
    Ok(())
}

pub fn setup(app: &AppHandle, shared: Shared) -> tauri::Result<()> {
    let window = app
        .get_webview_window("progress")
        .expect("Janela do overlay");
    let shortcut = app
        .global_shortcut()
        .on_shortcut("Ctrl+Shift+F10", |app, _, event| {
            if event.state == ShortcutState::Pressed {
                toggle_overlay(app);
            }
        })
        .is_ok();
    app.manage(Control {
        shortcut,
        ..Default::default()
    });
    let position = shared.lock().unwrap().db.overlay_position().ok().flatten();
    place(&window, position, 0);
    tauri::async_runtime::spawn(run(app.clone(), shared));
    Ok(())
}

fn place(window: &WebviewWindow, position: Option<(i32, i32)>, offset: usize) {
    let monitors = window.available_monitors().unwrap_or_default();
    if let Some((x, y)) = position {
        if monitors.iter().any(|m| {
            let a = m.work_area();
            x >= a.position.x
                && y >= a.position.y
                && x.saturating_add(90) < a.position.x.saturating_add_unsigned(a.size.width)
                && y.saturating_add(40) < a.position.y.saturating_add_unsigned(a.size.height)
        }) && window.set_position(PhysicalPosition::new(x, y)).is_ok()
        {
            return;
        }
    }
    let _ = window.center();
    if offset != 0 {
        if let Ok(Some(m)) = window.current_monitor() {
            let a = m.work_area();
            let size = window.outer_size().unwrap_or_default();
            // Leave the center free for the combined panel.
            let offset = if offset == 5 { 10 } else { offset };
            let x = a.position.x
                + (a.size.width.saturating_sub(size.width) * ((offset - 1) % 3) as u32 / 2) as i32;
            let y = a.position.y
                + (a.size.height.saturating_sub(size.height)
                    * (if offset == 10 {
                        1
                    } else {
                        ((offset - 1) / 3) * 2
                    }) as u32
                    / 4) as i32;
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
    }
}

async fn run(app: AppHandle, shared: Shared) {
    let ctl = app.state::<Control>();
    let mut rule = Visibility::default();
    let mut previous = HashMap::new();
    let mut last = HashMap::new();
    let mut passes = HashMap::new();
    loop {
        let (visible, opts, mut data) = {
            let state = shared.lock().unwrap();
            let opts = &state.config.overlay;
            let demo = ctl.demo.lock().unwrap();
            let phase = if state.paused {
                demo.as_str()
            } else {
                state.status.phase.as_str()
            };
            let visible = rule.update(
                opts.mode,
                phase,
                state.paused || state.status.online,
                ctl.toggle.swap(false, Relaxed),
            );
            let data = if visible {
                json!({"options":opts,"sim":state.paused,"phase":phase,"data":opts.payload(&state.progress)})
            } else {
                Value::Null
            };
            (visible, opts.clone(), data)
        };
        ctl.visible.store(visible, Relaxed);
        let restore = ctl.restore.lock().unwrap().take();
        if !visible && previous.is_empty() && restore.is_none() {
            tokio::time::sleep(Duration::from_millis(400)).await;
            continue;
        }
        let panels = opts.panels();
        if let Some(positions) = &restore {
            let state = shared.lock().unwrap();
            let _ = state.db.restore_widgets(positions);
            last.clear()
        }
        for (label, w) in app.webview_windows() {
            let Some(id) = slot(&label) else { continue };
            if let Some(positions) = &restore {
                place(&w, positions.get(id - 1).copied().flatten(), id - 1)
            }
            if !panels.iter().any(|p| p.0 == label) {
                if id == 1 {
                    let _ = w.hide();
                } else {
                    let _ = w.destroy();
                }
                previous.remove(&label);
                passes.remove(&label);
                last.remove(&label);
                continue;
            }
            if !visible && previous.remove(&label).is_some() {
                let _ = w.hide();
            }
        }
        if visible {
            for (label, widgets) in panels {
                let Some(id) = slot(&label) else { continue };
                let w = if let Some(w) = app.get_webview_window(&label) {
                    w
                } else {
                    let Ok(w) = WebviewWindowBuilder::new(
                        &app,
                        label.clone(),
                        WebviewUrl::App("index.html".into()),
                    )
                    .title(format!("Nexus • {}", widgets[0]))
                    .visible(false)
                    .focused(false)
                    .focusable(false)
                    .inner_size(opts.width as f64, 160.)
                    .transparent(true)
                    .shadow(false)
                    .decorations(false)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .resizable(false)
                    .build() else {
                        continue;
                    };
                    let position = shared.lock().unwrap().db.widget_position(id).ok().flatten();
                    place(&w, position, id - 1);
                    w
                };
                if passes.get(&label) != Some(&opts.passthrough)
                    && w.set_ignore_cursor_events(opts.passthrough).is_ok()
                {
                    passes.insert(label.clone(), opts.passthrough);
                }
                data["options"]["widgets"] = json!(widgets);
                if previous.get(&label) != Some(&data) || !w.is_visible().unwrap_or(false) {
                    let _ = app.emit_to(label.as_str(), "hud-update", &data);
                    previous.insert(label.clone(), data.clone());
                }
                if let Ok(pos) = w.outer_position() {
                    if last.get(&label) != Some(&pos) {
                        let _ = shared.lock().unwrap().db.move_widget(id, pos.x, pos.y);
                        last.insert(label, pos);
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
}
