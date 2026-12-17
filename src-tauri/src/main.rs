#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
fn main() {
    desktop::start()
}
#[cfg(not(windows))]
fn main() {
    println!("Interface disponível no Windows. Execute cargo test para testar o núcleo.")
}
