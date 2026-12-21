use tauri::{
    menu::{Menu, MenuEvent, MenuItem},
    webview::{PermissionKind, PermissionResponse, WebviewBuilder},
    window::WindowBuilder,
    App, AppHandle, Manager, PhysicalPosition, PhysicalSize, Url, WebviewUrl, WindowEvent,
};

const MAIN: &str = "main";
pub(crate) const HOME: &str = "https://chatgpt.com/";

pub fn install(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|config| config.label == MAIN)
        .expect("missing main window configuration");

    let home = MenuItem::with_id(app, "home", "Home", true, Some("Ctrl+Shift+H"))?;
    let back = MenuItem::with_id(app, "back", "Back", true, Some("Alt+Left"))?;
    let forward = MenuItem::with_id(app, "forward", "Forward", true, Some("Alt+Right"))?;
    let reload = MenuItem::with_id(app, "reload", "Reload", true, Some("Ctrl+R"))?;
    let menu = Menu::with_items(app, &[&home, &back, &forward, &reload])?;

    let window = WindowBuilder::from_config(app, config)?
        .visible(false)
        .decorations(false)
        .shadow(true)
        .menu(menu.clone())
        .build()?;
    // Keep the menu registered for keyboard shortcuts, but remove its visible bar.
    window.hide_menu()?;
    let hwnd = window.hwnd()?;
    crate::windows_titlebar::install(hwnd, menu)?;

    let inset = crate::windows_titlebar::height(hwnd);
    let size = window.inner_size()?;
    let page = window.add_child(
        WebviewBuilder::new(MAIN, WebviewUrl::External(Url::parse(HOME)?)).on_permission_request(
            |webview, kind| match kind {
                PermissionKind::Microphone
                    if webview.url().is_ok_and(|url| {
                        url.scheme() == "https"
                            && url.host_str() == Some("chatgpt.com")
                            && url.port().is_none()
                    }) =>
                {
                    PermissionResponse::Default
                }
                PermissionKind::Microphone | PermissionKind::Camera => PermissionResponse::Deny,
                _ => PermissionResponse::Default,
            },
        ),
        PhysicalPosition::new(0, inset as i32),
        PhysicalSize::new(size.width, size.height.saturating_sub(inset)),
    )?;
    page.set_auto_resize(false)?;
    crate::windows_titlebar::connect(&window, &page)?;

    let resized_page = page.clone();
    let resized_window = window.clone();
    window.on_window_event(move |event| {
        if matches!(
            event,
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }
        ) {
            if let (Ok(hwnd), Ok(size)) = (resized_window.hwnd(), resized_window.inner_size()) {
                let inset = crate::windows_titlebar::height(hwnd);
                let _ = resized_page.set_bounds(tauri::Rect {
                    position: PhysicalPosition::new(0, inset as i32).into(),
                    size: PhysicalSize::new(size.width, size.height.saturating_sub(inset)).into(),
                });
            }
        }
    });
    window.show()?;
    Ok(())
}

pub fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    let Some(window) = app.get_window(MAIN) else {
        return;
    };
    use crate::windows_titlebar::PageAction;
    let action = match event.id().as_ref() {
        "home" => PageAction::Home,
        "back" => PageAction::Back,
        "forward" => PageAction::Forward,
        "reload" => PageAction::Reload,
        _ => return,
    };
    if let Ok(hwnd) = window.hwnd() {
        crate::windows_titlebar::post_page_action(hwnd, action);
    }
}
