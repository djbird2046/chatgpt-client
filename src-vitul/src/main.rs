#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

#[cfg(target_os = "macos")]
mod external;
#[cfg(target_os = "macos")]
mod loading;
#[cfg(target_os = "macos")]
mod navigation;
#[cfg(target_os = "macos")]
mod shade;
#[cfg(target_os = "macos")]
mod titlebar;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_titlebar;

fn main() {
    let builder = tauri::Builder::default();

    #[cfg(target_os = "macos")]
    let builder = builder
        .setup(navigation::install)
        .on_permission_request(|webview, kind| {
            use tauri::webview::{PermissionKind, PermissionResponse};

            match kind {
                PermissionKind::Microphone
                    if webview
                        .url()
                        .is_ok_and(|url| navigation::is_chatgpt_site(&url)) =>
                {
                    PermissionResponse::Default
                }
                PermissionKind::Microphone | PermissionKind::Camera => PermissionResponse::Deny,
                _ => PermissionResponse::Default,
            }
        })
        .on_menu_event(navigation::on_menu_event);

    #[cfg(target_os = "windows")]
    let builder = builder
        .setup(windows::install)
        .on_menu_event(windows::on_menu_event);

    builder
        .run(tauri::generate_context!())
        .expect("failed to run ChatGPT Client");
}
