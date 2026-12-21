use std::{
    cell::{Cell, RefCell},
    mem::size_of,
};

use tauri::{
    menu::{ContextMenu, Menu},
    Url, Webview, Window,
};
use webview2_com::{
    take_pwstr, AcceleratorKeyPressedEventHandler, ExecuteScriptCompletedHandler,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2, COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
        COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
    },
    SourceChangedEventHandler,
};
use windows::{
    core::{Error, HSTRING, PWSTR},
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{Dwm::*, Gdi::*},
        UI::{
            Controls::WM_MOUSELEAVE,
            HiDpi::GetDpiForWindow,
            Input::KeyboardAndMouse::{
                GetKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TME_NONCLIENT,
                TRACKMOUSEEVENT, VIRTUAL_KEY, VK_CONTROL, VK_H, VK_LEFT, VK_MENU, VK_R, VK_RIGHT,
                VK_SHIFT,
            },
            Shell::{DefSubclassProc, GetWindowSubclass, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    },
};

const SUBCLASS: usize = 0x43475054;
const COLOR_TIMER: usize = 0x43475054;
const UPDATE_SOURCE: u32 = WM_APP + 0x25;
const UPDATE_COLOR: u32 = WM_APP + 0x26;
const PAGE_ACTION: u32 = WM_APP + 0x27;
const COLOR_SCRIPT: &str = include_str!("windows-titlebar-color.js");

struct Titlebar {
    menu: Menu<tauri::Wry>,
    more: Cell<bool>,
    hovered: Cell<Option<CaptionButton>>,
    pressed: Cell<Option<CaptionButton>>,
    color: Cell<u32>,
    page: RefCell<Option<ICoreWebView2>>,
    sampling: Cell<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptionButton {
    More,
    Minimize,
    Maximize,
    Close,
}

#[repr(usize)]
pub enum PageAction {
    Home = 1,
    Back,
    Forward,
    Reload,
}

pub fn post_page_action(hwnd: HWND, action: PageAction) {
    unsafe {
        let _ = PostMessageW(Some(hwnd), PAGE_ACTION, WPARAM(action as usize), LPARAM(0));
    }
}

const BUTTONS: [CaptionButton; 4] = [
    CaptionButton::More,
    CaptionButton::Minimize,
    CaptionButton::Maximize,
    CaptionButton::Close,
];

pub fn install(hwnd: HWND, menu: Menu<tauri::Wry>) -> Result<(), Error> {
    let initial_color = unsafe { GetSysColor(COLOR_WINDOW) } & 0xffffff;
    let state = Box::new(Titlebar {
        menu,
        more: Cell::new(false),
        hovered: Cell::new(None),
        pressed: Cell::new(None),
        color: Cell::new(initial_color),
        page: RefCell::new(None),
        sampling: Cell::new(false),
    });
    let pointer = Box::into_raw(state);
    // All subclass messages and WebView2 callbacks execute on the window's UI thread.
    unsafe {
        if !SetWindowSubclass(hwnd, Some(subclass), SUBCLASS, pointer as usize).as_bool() {
            drop(Box::from_raw(pointer));
            return Err(Error::from_thread());
        }
        update_caption(hwnd, initial_color);
        SetTimer(Some(hwnd), COLOR_TIMER, 300, None);
    }
    Ok(())
}

pub fn connect(window: &Window, page: &Webview) -> tauri::Result<()> {
    let raw = window.hwnd()?.0 as usize;
    page.with_webview(move |view| unsafe {
        let hwnd = HWND(raw as _);
        let mut data = 0;
        if !GetWindowSubclass(hwnd, Some(subclass), SUBCLASS, Some(&mut data)).as_bool() {
            return;
        }
        let controller = view.controller();
        let Ok(core) = controller.CoreWebView2() else {
            return;
        };
        let state = &*(data as *const Titlebar);
        *state.page.borrow_mut() = Some(core.clone());
        let mut token = 0;
        let _ = core.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(sender) = sender {
                    update_source(hwnd, &sender);
                }
                Ok(())
            })),
            &mut token,
        );
        let _ = controller.add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                args.KeyEventKind(&mut kind)?;
                if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                    && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                {
                    return Ok(());
                }
                let mut key = 0;
                args.VirtualKey(&mut key)?;
                let pressed = |key: VIRTUAL_KEY| GetKeyState(key.0 as i32) < 0;
                let action = match (
                    VIRTUAL_KEY(key as u16),
                    pressed(VK_CONTROL),
                    pressed(VK_SHIFT),
                    pressed(VK_MENU),
                ) {
                    (VK_H, true, true, false) => PageAction::Home,
                    (VK_LEFT, false, false, true) => PageAction::Back,
                    (VK_RIGHT, false, false, true) => PageAction::Forward,
                    (VK_R, true, false, false) => PageAction::Reload,
                    _ => return Ok(()),
                };
                args.SetHandled(true)?;
                // WebView2 disallows synchronous navigation from inside this callback.
                post_page_action(hwnd, action);
                Ok(())
            })),
            &mut token,
        );
        update_source(hwnd, &core);
        request_color(hwnd, state);
    })
}

fn show_more(url: &Url) -> bool {
    url.as_str() != "about:blank"
        && !(url.scheme() == "https"
            && url.host_str() == Some("chatgpt.com")
            && url.port().is_none()
            && url.path() == "/")
}

fn update_source(hwnd: HWND, page: &ICoreWebView2) {
    unsafe {
        let mut source = PWSTR::null();
        if page.Source(&mut source).is_ok() {
            let visible = Url::parse(&take_pwstr(source)).is_ok_and(|url| show_more(&url));
            let _ = PostMessageW(
                Some(hwnd),
                UPDATE_SOURCE,
                WPARAM(visible as usize),
                LPARAM(0),
            );
        }
    }
}

fn request_color(hwnd: HWND, state: &Titlebar) {
    if state.sampling.get() {
        return;
    }
    let Some(page) = state.page.borrow().clone() else {
        return;
    };
    state.sampling.set(true);
    let handler = ExecuteScriptCompletedHandler::create(Box::new(move |result, value| {
        let color = if result.is_ok() {
            value.parse::<u32>().ok().filter(|color| *color <= 0xffffff)
        } else {
            None
        };
        unsafe {
            let _ = PostMessageW(
                Some(hwnd),
                UPDATE_COLOR,
                WPARAM(color.unwrap_or(u32::MAX) as usize),
                LPARAM(0),
            );
        }
        Ok(())
    }));
    if unsafe { page.ExecuteScript(&HSTRING::from(COLOR_SCRIPT), &handler) }.is_err() {
        state.sampling.set(false);
    }
}

pub fn height(hwnd: HWND) -> u32 {
    scale(hwnd, 32).max(1) as u32
}

fn scale(hwnd: HWND, dip: i32) -> i32 {
    (dip * unsafe { GetDpiForWindow(hwnd) } as i32 + 48) / 96
}

fn is_dark(color: u32) -> bool {
    let (red, green, blue) = (color & 255, (color >> 8) & 255, (color >> 16) & 255);
    red * 299 + green * 587 + blue * 114 < 128_000
}

unsafe fn update_caption(hwnd: HWND, color: u32) {
    let dark = u32::from(is_dark(color));
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark as *const _ as _,
        size_of::<u32>() as u32,
    );
    let _ = InvalidateRect(Some(hwnd), None, false);
}

unsafe fn titlebar_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    let _ = GetClientRect(hwnd, &mut rect);
    rect.bottom = rect.bottom.min(height(hwnd) as i32);
    rect
}

unsafe fn button_rect(hwnd: HWND, button: CaptionButton) -> RECT {
    let mut rect = titlebar_rect(hwnd);
    let index = match button {
        CaptionButton::Close => 0,
        CaptionButton::Maximize => 1,
        CaptionButton::Minimize => 2,
        CaptionButton::More => 3,
    };
    let width = scale(hwnd, 46);
    rect.right -= index * width;
    rect.left = rect.right - width;
    rect
}

unsafe fn button_at(hwnd: HWND, state: &Titlebar, cursor: POINT) -> Option<CaptionButton> {
    BUTTONS.into_iter().find(|button| {
        (*button != CaptionButton::More || state.more.get())
            && contains(button_rect(hwnd, *button), cursor)
    })
}

fn point(lparam: LPARAM) -> POINT {
    POINT {
        x: lparam.0 as i16 as i32,
        y: (lparam.0 >> 16) as i16 as i32,
    }
}

fn contains(rect: RECT, point: POINT) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

unsafe fn fill(hdc: HDC, rect: &RECT, color: u32) {
    let brush = CreateSolidBrush(COLORREF(color));
    FillRect(hdc, rect, brush);
    let _ = DeleteObject(brush.into());
}

unsafe fn paint(hwnd: HWND, state: &Titlebar) {
    let mut ps = PAINTSTRUCT::default();
    let dc = BeginPaint(hwnd, &mut ps);
    let color = state.color.get();
    fill(dc, &titlebar_rect(hwnd), color);
    for button in BUTTONS {
        if button == CaptionButton::More && !state.more.get() {
            continue;
        }
        let rect = button_rect(hwnd, button);
        let dark = is_dark(color);
        let active = state.hovered.get() == Some(button) || state.pressed.get() == Some(button);
        if active {
            let alpha = if state.pressed.get() == Some(button) {
                22
            } else {
                12
            };
            let blend = |component: u32| {
                if dark {
                    component.saturating_add(alpha).min(255)
                } else {
                    component.saturating_sub(alpha)
                }
            };
            let hover = blend(color & 255)
                | blend((color >> 8) & 255) << 8
                | blend((color >> 16) & 255) << 16;
            fill(
                dc,
                &rect,
                if button == CaptionButton::Close {
                    0x2311e8
                } else {
                    hover
                },
            );
        }
        let icon = if dark || (active && button == CaptionButton::Close) {
            0xf0f0f0
        } else {
            0x202020
        };
        let middle = (rect.left + rect.right) / 2;
        let y = (rect.top + rect.bottom) / 2;
        if button == CaptionButton::More {
            let diameter = scale(hwnd, 3).max(2);
            for offset in [-5, 0, 5] {
                let x = middle + scale(hwnd, offset) - diameter / 2;
                let top = y - diameter / 2;
                fill(
                    dc,
                    &RECT {
                        left: x,
                        top,
                        right: x + diameter,
                        bottom: top + diameter,
                    },
                    icon,
                );
            }
            continue;
        }

        let pen = CreatePen(PS_SOLID, scale(hwnd, 1).max(1), COLORREF(icon));
        let previous_pen = SelectObject(dc, pen.into());
        let previous_brush = SelectObject(dc, GetStockObject(NULL_BRUSH));
        let half = scale(hwnd, 5);
        let left = middle - half;
        let right = middle + half;
        let top = y - half;
        let bottom = y + half;
        match button {
            CaptionButton::Minimize => line(dc, left, y, right + 1, y),
            CaptionButton::Maximize if IsZoomed(hwnd).as_bool() => {
                let shift = scale(hwnd, 2).max(1);
                let _ = Rectangle(dc, left, top + shift, right - shift + 1, bottom + 1);
                line(dc, left + shift, top, right + 1, top);
                line(dc, right, top, right, bottom - shift + 1);
                line(dc, right, bottom - shift, right - shift, bottom - shift);
                line(dc, left + shift, top, left + shift, top + shift);
            }
            CaptionButton::Maximize => {
                let _ = Rectangle(dc, left, top, right + 1, bottom + 1);
            }
            CaptionButton::Close => {
                line(dc, left, top, right + 1, bottom + 1);
                line(dc, right, top, left - 1, bottom + 1);
            }
            CaptionButton::More => {}
        }
        SelectObject(dc, previous_pen);
        SelectObject(dc, previous_brush);
        let _ = DeleteObject(pen.into());
    }
    let _ = EndPaint(hwnd, &ps);
}

unsafe fn line(dc: HDC, x: i32, y: i32, end_x: i32, end_y: i32) {
    let _ = MoveToEx(dc, x, y, None);
    let _ = LineTo(dc, end_x, end_y);
}

unsafe fn invoke_button(hwnd: HWND, state: &Titlebar, button: CaptionButton) {
    let command = match button {
        CaptionButton::More => {
            let menu = state.menu.clone();
            let rect = button_rect(hwnd, button);
            let mut anchor = POINT {
                x: rect.right,
                y: rect.bottom,
            };
            let _ = ClientToScreen(hwnd, &mut anchor);
            if let Ok(popup) = menu.hpopupmenu() {
                let _ = TrackPopupMenuEx(
                    HMENU(popup as _),
                    TPM_RIGHTALIGN.0 | TPM_TOPALIGN.0,
                    anchor.x,
                    anchor.y,
                    hwnd,
                    None,
                );
            }
            return;
        }
        CaptionButton::Minimize => SC_MINIMIZE,
        CaptionButton::Maximize if IsZoomed(hwnd).as_bool() => SC_RESTORE,
        CaptionButton::Maximize => SC_MAXIMIZE,
        CaptionButton::Close => SC_CLOSE,
    };
    let _ = PostMessageW(
        Some(hwnd),
        WM_SYSCOMMAND,
        WPARAM(command as usize),
        LPARAM(0),
    );
}

unsafe extern "system" fn subclass(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    let state = &*(data as *const Titlebar);
    if message == WM_NCDESTROY {
        let _ = KillTimer(Some(hwnd), COLOR_TIMER);
        let _ = RemoveWindowSubclass(hwnd, Some(subclass), SUBCLASS);
        drop(Box::from_raw(data as *mut Titlebar));
        return DefSubclassProc(hwnd, message, wparam, lparam);
    }

    match message {
        WM_NCHITTEST => {
            let hit = DefSubclassProc(hwnd, message, wparam, lparam);
            if hit.0 == HTCLIENT as isize || hit.0 == HTCAPTION as isize {
                let mut cursor = point(lparam);
                let _ = ScreenToClient(hwnd, &mut cursor);
                if contains(titlebar_rect(hwnd), cursor) {
                    // Returning the native maximize hit code also enables Windows snap layouts.
                    return LRESULT(match button_at(hwnd, state, cursor) {
                        Some(CaptionButton::Maximize) => HTMAXBUTTON,
                        Some(_) => HTCLIENT,
                        None => HTCAPTION,
                    } as isize);
                }
            }
            return hit;
        }
        WM_PAINT => {
            paint(hwnd, state);
            return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEMOVE | WM_NCMOUSEMOVE => {
            let mut cursor = point(lparam);
            if message == WM_NCMOUSEMOVE {
                let _ = ScreenToClient(hwnd, &mut cursor);
            }
            let hover = button_at(hwnd, state, cursor);
            if state.hovered.replace(hover) != hover {
                let _ = InvalidateRect(Some(hwnd), None, false);
                if hover.is_some() {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: if message == WM_NCMOUSEMOVE {
                            TME_LEAVE | TME_NONCLIENT
                        } else {
                            TME_LEAVE
                        },
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut track);
                }
            }
        }
        WM_MOUSELEAVE | WM_NCMOUSELEAVE => {
            state.hovered.set(None);
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
        WM_LBUTTONDOWN | WM_NCLBUTTONDOWN => {
            let mut cursor = point(lparam);
            if message == WM_NCLBUTTONDOWN {
                let _ = ScreenToClient(hwnd, &mut cursor);
            }
            if let Some(button) = button_at(hwnd, state, cursor) {
                state.pressed.set(Some(button));
                let _ = SetCapture(hwnd);
                let _ = InvalidateRect(Some(hwnd), None, false);
                return LRESULT(0);
            }
        }
        WM_LBUTTONUP | WM_NCLBUTTONUP => {
            if let Some(pressed) = state.pressed.take() {
                let mut cursor = point(lparam);
                if message == WM_NCLBUTTONUP {
                    let _ = ScreenToClient(hwnd, &mut cursor);
                }
                let _ = ReleaseCapture();
                let _ = InvalidateRect(Some(hwnd), None, false);
                if button_at(hwnd, state, cursor) == Some(pressed) {
                    invoke_button(hwnd, state, pressed);
                }
                return LRESULT(0);
            }
        }
        WM_CAPTURECHANGED => {
            state.pressed.set(None);
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
        WM_TIMER if wparam.0 == COLOR_TIMER => {
            if !IsIconic(hwnd).as_bool() {
                request_color(hwnd, state);
            }
            return LRESULT(0);
        }
        UPDATE_SOURCE => {
            state.more.set(wparam.0 != 0);
            state.hovered.set(None);
            let _ = InvalidateRect(Some(hwnd), None, false);
            return LRESULT(0);
        }
        UPDATE_COLOR => {
            state.sampling.set(false);
            let color = wparam.0 as u32;
            if color <= 0xffffff && state.color.replace(color) != color {
                update_caption(hwnd, color);
            }
            return LRESULT(0);
        }
        PAGE_ACTION => {
            if let Some(page) = state.page.borrow().clone() {
                let result = match wparam.0 {
                    action if action == PageAction::Home as usize => {
                        page.Navigate(&HSTRING::from(crate::windows::HOME))
                    }
                    action if action == PageAction::Back as usize => page.GoBack(),
                    action if action == PageAction::Forward as usize => page.GoForward(),
                    action if action == PageAction::Reload as usize => page.Reload(),
                    _ => return LRESULT(0),
                };
                if let Err(error) = result {
                    eprintln!("Page navigation failed: {error}");
                }
            }
            return LRESULT(0);
        }
        WM_SIZE => {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
        WM_DPICHANGED => {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}
