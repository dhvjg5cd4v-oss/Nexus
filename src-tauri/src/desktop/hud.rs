use nexus::{lcu::Shared, overlay::Visibility};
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
    app.get_webview_window("progress")
        .ok_or("Overlay indisponível")?
        .center()
        .map_err(|_| "Falha ao centralizar".into())
}
#[tauri::command]
pub fn drag_overlay(window: WebviewWindow, state: tauri::State<Shared>) {
    if window.label() == "progress" && state.lock().unwrap().config.overlay.movable() {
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
    if window.label() != "progress" || !app.state::<Control>().visible.load(Relaxed) {
        return Ok(());
    }
    let opts = app.state::<Shared>().lock().unwrap().config.overlay.clone();
    if opts.streamer != streamer {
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
    let restored = position.is_some_and(|(x, y)| {
        window
            .available_monitors()
            .unwrap_or_default()
            .iter()
            .any(|m| {
                let a = m.work_area();
                x >= a.position.x
                    && y >= a.position.y
                    && x.saturating_add(90) < a.position.x.saturating_add_unsigned(a.size.width)
                    && y.saturating_add(40) < a.position.y.saturating_add_unsigned(a.size.height)
            })
            && window.set_position(PhysicalPosition::new(x, y)).is_ok()
    });
    if !restored {
        let _ = window.center();
    }
    tauri::async_runtime::spawn(run(app.clone(), shared, window));
    Ok(())
}

async fn run(app: AppHandle, shared: Shared, window: WebviewWindow) {
    let ctl = app.state::<Control>();
    let mut rule = Visibility::default();
    let mut last = None;
    let mut passthrough = false;
    let mut previous = Value::Null;
    loop {
        let (visible, pass, data) = {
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
            let p = &state.progress;
            let data = if visible {
                json!({"options":opts,"sim":state.paused,"phase":phase,"data":opts.payload(p)})
            } else {
                Value::Null
            };
            (visible, opts.passthrough, data)
        };
        let was = ctl.visible.swap(visible, Relaxed);
        if !visible && was {
            let _ = window.hide();
        }
        if pass != passthrough && window.set_ignore_cursor_events(pass).is_ok() {
            passthrough = pass;
        }
        if visible {
            if data != previous || !window.is_visible().unwrap_or(false) {
                let _ = app.emit_to("progress", "hud-update", &data);
            }
            if let Ok(pos) = window.outer_position() {
                if last != Some(pos) {
                    let _ = shared.lock().unwrap().db.move_overlay(pos.x, pos.y);
                    last = Some(pos);
                }
            }
        }
        previous = data;
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
}
