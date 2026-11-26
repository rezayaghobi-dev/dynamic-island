//! X11 fullscreen / obscured-island detection.
//!
//! The island hides (really unmaps) while the topmost relevant window on the
//! island's monitor is fullscreen. Detection is driven by X11 property and
//! window events on `_NET_ACTIVE_WINDOW`, `_NET_CLIENT_LIST_STACKING` and
//! `_NET_WM_STATE`; there is no polling loop. The only timed wait is the short
//! focus-restore check that runs right after the island is shown again.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    send_event as send_x11_event, Atom, AtomEnum, ChangeWindowAttributesAux, ClientMessageData,
    ClientMessageEvent, ConnectionExt, EventMask, InputFocus, MapState, Window,
};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::{atom_manager, CURRENT_TIME};

use crate::{AppState, MonitorRect};

pub const FULLSCREEN_HIDDEN_EVENT: &str = "fullscreen-hidden-change";

impl MonitorRect {
    fn right(&self) -> i32 {
        self.x.saturating_add(self.width as i32)
    }

    fn bottom(&self) -> i32 {
        self.y.saturating_add(self.height as i32)
    }

    fn area(&self) -> u64 {
        self.width as u64 * self.height as u64
    }

    fn contains_center(&self, win_x: i32, win_y: i32, win_w: u32, win_h: u32) -> bool {
        let cx = win_x.saturating_add(win_w as i32 / 2);
        let cy = win_y.saturating_add(win_h as i32 / 2);
        cx >= self.x && cx < self.right() && cy >= self.y && cy < self.bottom()
    }
}

atom_manager! {
    pub Atoms: AtomsCookie {
        _NET_ACTIVE_WINDOW,
        _NET_CLIENT_LIST,
        _NET_CLIENT_LIST_STACKING,
        _NET_WM_PID,
        _NET_CURRENT_DESKTOP,
        _NET_WM_DESKTOP,
        _NET_WM_STATE,
        _NET_WM_STATE_FULLSCREEN,
        _NET_WM_STATE_MAXIMIZED_VERT,
        _NET_WM_STATE_MAXIMIZED_HORZ,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DESKTOP,
        _NET_WM_WINDOW_TYPE_DOCK,
        _NET_WM_WINDOW_TYPE_PANEL,
        _NET_WM_WINDOW_TYPE_NOTIFICATION,
        _NET_WM_WINDOW_TYPE_MENU,
        _NET_WM_WINDOW_TYPE_DROPDOWN_MENU,
        _NET_WM_WINDOW_TYPE_POPUP_MENU,
        _NET_WM_WINDOW_TYPE_TOOLTIP,
    }
}

struct WindowInfo {
    id: Window,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

/// Read a 32-bit property. Missing windows/properties and races with windows
/// that disappear mid-query simply yield an empty list.
fn atom_values<C: Connection>(conn: &C, window: Window, property: Atom) -> Vec<u32> {
    let Ok(cookie) = conn.get_property(false, window, property, AtomEnum::ANY, 0, 256) else {
        return Vec::new();
    };
    let Ok(reply) = cookie.reply() else {
        return Vec::new();
    };
    reply.value32().map(|values| values.collect()).unwrap_or_default()
}

fn window_info<C: Connection>(conn: &C, root: Window, window: Window) -> Option<WindowInfo> {
    let attrs = conn.get_window_attributes(window).ok()?.reply().ok()?;
    if attrs.map_state != MapState::VIEWABLE || attrs.class == x11rb::protocol::xproto::WindowClass::INPUT_ONLY {
        return None;
    }
    let geom = conn.get_geometry(window).ok()?.reply().ok()?;
    let coords = conn
        .translate_coordinates(window, root, 0, 0)
        .ok()?
        .reply()
        .ok()?;
    Some(WindowInfo {
        id: window,
        x: coords.dst_x as i32,
        y: coords.dst_y as i32,
        width: geom.width as u32,
        height: geom.height as u32,
    })
}

fn active_window<C: Connection>(conn: &C, root: Window, atoms: &Atoms) -> Option<Window> {
    atom_values(conn, root, atoms._NET_ACTIVE_WINDOW)
        .first()
        .copied()
        .filter(|&window| window != 0)
}

fn is_on_current_desktop<C: Connection>(
    conn: &C,
    root: Window,
    atoms: &Atoms,
    window: Window,
) -> bool {
    let current = atom_values(conn, root, atoms._NET_CURRENT_DESKTOP)
        .first()
        .copied()
        .unwrap_or(0);
    let desktop = atom_values(conn, window, atoms._NET_WM_DESKTOP)
        .first()
        .copied()
        .unwrap_or(current);
    // 0xFFFFFFFF means sticky / shown on all desktops.
    desktop == 0xFFFF_FFFF || desktop == current
}

fn is_own_process_window<C: Connection>(conn: &C, atoms: &Atoms, window: Window) -> bool {
    let pid = atom_values(conn, window, atoms._NET_WM_PID)
        .first()
        .copied()
        .unwrap_or(0);
    pid != 0 && pid == std::process::id()
}

fn is_regular_window<C: Connection>(conn: &C, atoms: &Atoms, window: Window) -> bool {
    let types = atom_values(conn, window, atoms._NET_WM_WINDOW_TYPE);
    !types.iter().any(|&kind| {
        kind == atoms._NET_WM_WINDOW_TYPE_DESKTOP
            || kind == atoms._NET_WM_WINDOW_TYPE_DOCK
            || kind == atoms._NET_WM_WINDOW_TYPE_PANEL
            || kind == atoms._NET_WM_WINDOW_TYPE_NOTIFICATION
            || kind == atoms._NET_WM_WINDOW_TYPE_MENU
            || kind == atoms._NET_WM_WINDOW_TYPE_DROPDOWN_MENU
            || kind == atoms._NET_WM_WINDOW_TYPE_POPUP_MENU
            || kind == atoms._NET_WM_WINDOW_TYPE_TOOLTIP
    })
}

fn covers_monitor(info: &WindowInfo, monitor: &MonitorRect) -> bool {
    let monitor_area = monitor.area();
    let window_area = info.width as u64 * info.height as u64;
    if monitor_area == 0 || window_area * 100 < monitor_area * 98 {
        return false;
    }

    let left = info.x.max(monitor.x);
    let top = info.y.max(monitor.y);
    let right = info
        .x
        .saturating_add(info.width as i32)
        .min(monitor.right());
    let bottom = info
        .y
        .saturating_add(info.height as i32)
        .min(monitor.bottom());
    if right <= left || bottom <= top {
        return false;
    }
    let intersection = (right - left) as u64 * (bottom - top) as u64;
    intersection * 100 >= monitor_area * 98
}

fn is_fullscreen<C: Connection>(
    conn: &C,
    atoms: &Atoms,
    info: &WindowInfo,
    monitor: &MonitorRect,
) -> bool {
    let states = atom_values(conn, info.id, atoms._NET_WM_STATE);
    if states.contains(&atoms._NET_WM_STATE_FULLSCREEN) {
        return true;
    }
    // A maximized window is explicitly not treated as fullscreen.
    if states.contains(&atoms._NET_WM_STATE_MAXIMIZED_VERT)
        || states.contains(&atoms._NET_WM_STATE_MAXIMIZED_HORZ)
    {
        return false;
    }
    // Fallback for games that cover the monitor without setting EWMH state.
    covers_monitor(info, monitor)
}

/// True when the topmost relevant window on the island's monitor is fullscreen.
fn evaluate<C: Connection>(
    conn: &C,
    root: Window,
    atoms: &Atoms,
    own_window: Window,
    monitor: &MonitorRect,
) -> bool {
    let mut stacking = atom_values(conn, root, atoms._NET_CLIENT_LIST_STACKING);
    if stacking.is_empty() {
        stacking = atom_values(conn, root, atoms._NET_CLIENT_LIST);
    }

    for &window in stacking.iter().rev() {
        if window == root || window == own_window || is_own_process_window(conn, atoms, window) {
            continue;
        }
        let Some(info) = window_info(conn, root, window) else {
            continue;
        };
        if !monitor.contains_center(info.x, info.y, info.width, info.height) {
            continue;
        }
        if !is_on_current_desktop(conn, root, atoms, window) {
            continue;
        }
        if !is_regular_window(conn, atoms, window) {
            continue;
        }
        if atom_values(conn, window, atoms._NET_WM_STATE).contains(&atoms._NET_WM_STATE_HIDDEN) {
            continue;
        }

        // This is the topmost relevant window on the island's monitor; its
        // state decides whether the island may stay visible.
        return is_fullscreen(conn, atoms, &info, monitor);
    }

    false
}

fn subscribe_to_window<C: Connection>(conn: &C, window: Window) {
    let _ = conn.change_window_attributes(
        window,
        &ChangeWindowAttributesAux::new()
            .event_mask(EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY),
    );
}

/// Track every current client so that state changes and destruction of any
/// window (not just the focused one) wake the watcher.
fn subscribe_to_clients<C: Connection>(conn: &C, root: Window, atoms: &Atoms) {
    let mut clients = atom_values(conn, root, atoms._NET_CLIENT_LIST_STACKING);
    if clients.is_empty() {
        clients = atom_values(conn, root, atoms._NET_CLIENT_LIST);
    }
    for window in clients {
        if window != root {
            subscribe_to_window(conn, window);
        }
    }
}

fn island_monitor(app: &AppHandle) -> Option<MonitorRect> {
    let state = app.state::<AppState>();
    let guard = state.island_monitor_rect.lock().unwrap();
    *guard
}

fn hide_over_fullscreen_enabled() -> bool {
    crate::settings::load_settings_from_disk().hide_over_fullscreen
}

/// If showing the island actually grabbed the active window, hand focus back
/// to whatever was focused immediately before we showed it.
fn restore_focus_if_taken<C: Connection>(
    conn: &C,
    root: Window,
    atoms: &Atoms,
    own_window: Window,
    previous_active: Option<Window>,
) {
    let Some(previous) = previous_active else {
        return;
    };
    if previous == 0 || previous == own_window {
        return;
    }

    let deadline = Instant::now() + Duration::from_millis(250);
    loop {
        if active_window(conn, root, atoms) == Some(own_window) {
            // Ask the window manager to re-activate the previous window (pager
            // source indication), then set input focus directly as a fallback.
            let message = ClientMessageEvent::new(
                32,
                root,
                atoms._NET_ACTIVE_WINDOW,
                ClientMessageData::from([2u32, CURRENT_TIME, 0, 0, 0]),
            );
            let _ = send_x11_event(
                conn,
                false,
                root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                message,
            );
            let _ = conn.set_input_focus(InputFocus::POINTER_ROOT, previous, CURRENT_TIME);
            let _ = conn.flush();
            return;
        }
        if Instant::now() >= deadline {
            return;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

fn apply_visibility<C: Connection>(
    app: &AppHandle,
    conn: &C,
    root: Window,
    atoms: &Atoms,
    own_window: Window,
    obscured: bool,
) {
    let state = app.state::<AppState>();
    if state.fullscreen_hidden.load(Ordering::SeqCst) == obscured {
        return;
    }

    if obscured {
        state.fullscreen_hidden.store(true, Ordering::SeqCst);
        let _ = app.emit(FULLSCREEN_HIDDEN_EVENT, true);
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
    } else {
        // Capture focus immediately before showing, and only return it if the
        // show operation itself steals focus.
        let previous_active = active_window(conn, root, atoms);
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
        }
        state.fullscreen_hidden.store(false, Ordering::SeqCst);
        let _ = app.emit(FULLSCREEN_HIDDEN_EVENT, false);
        restore_focus_if_taken(conn, root, atoms, own_window, previous_active);
    }
}

fn evaluate_and_apply<C: Connection>(
    app: &AppHandle,
    conn: &C,
    root: Window,
    atoms: &Atoms,
    own_window: Window,
) {
    let obscured = match island_monitor(app) {
        Some(monitor) => {
            hide_over_fullscreen_enabled()
                && evaluate(conn, root, atoms, own_window, &monitor)
        }
        None => false,
    };
    apply_visibility(app, conn, root, atoms, own_window, obscured);
}

fn connect() -> Option<(RustConnection, Window, Atoms)> {
    let (conn, screen_num) = match x11rb::connect(None) {
        Ok(connection) => connection,
        Err(err) => {
            eprintln!("[dynamic-island] Fullscreen watcher: X11 connect failed: {err}");
            return None;
        }
    };
    let root = conn.setup().roots[screen_num].root;
    let atoms = match Atoms::new(&conn) {
        Ok(cookie) => match cookie.reply() {
            Ok(atoms) => atoms,
            Err(err) => {
                eprintln!("[dynamic-island] Fullscreen watcher: atom intern failed: {err}");
                return None;
            }
        },
        Err(err) => {
            eprintln!("[dynamic-island] Fullscreen watcher: atom request failed: {err}");
            return None;
        }
    };
    Some((conn, root, atoms))
}

/// Re-run a single evaluation on a fresh connection. Used at startup, when
/// the setting is toggled, and for manual refreshes.
pub fn refresh(app: &AppHandle) {
    let Some((conn, root, atoms)) = connect() else {
        return;
    };
    let own_window = app
        .state::<AppState>()
        .island_x11_id
        .load(Ordering::Relaxed);
    evaluate_and_apply(app, &conn, root, &atoms, own_window);
}

/// Start the event-driven X11 fullscreen watcher.
pub fn start(app: AppHandle, own_window: Window) {
    std::thread::Builder::new()
        .name("fullscreen-watcher".to_string())
        .spawn(move || {
            let Some((conn, root, atoms)) = connect() else {
                return;
            };

            let _ = conn.change_window_attributes(
                root,
                &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
            );
            subscribe_to_clients(&conn, root, &atoms);
            let _ = conn.flush();

            // Same evaluation as the event path, performed once at startup.
            evaluate_and_apply(&app, &conn, root, &atoms, own_window);

            loop {
                let event = match conn.wait_for_event() {
                    Ok(event) => event,
                    Err(err) => {
                        eprintln!("[dynamic-island] Fullscreen watcher stopped: {err}");
                        return;
                    }
                };

                let needs_evaluation = match event {
                    Event::PropertyNotify(event) => {
                        if event.window == root {
                            if event.atom == atoms._NET_CLIENT_LIST_STACKING
                                || event.atom == atoms._NET_CLIENT_LIST
                            {
                                subscribe_to_clients(&conn, root, &atoms);
                            }
                            event.atom == atoms._NET_CLIENT_LIST_STACKING
                                || event.atom == atoms._NET_CLIENT_LIST
                                || event.atom == atoms._NET_ACTIVE_WINDOW
                                || event.atom == atoms._NET_CURRENT_DESKTOP
                        } else {
                            true
                        }
                    }
                    Event::ConfigureNotify(_)
                    | Event::MapNotify(_)
                    | Event::UnmapNotify(_)
                    | Event::DestroyNotify(_) => true,
                    // BadWindow / BadDrawable races are expected when windows
                    // vanish mid-query; keep watching instead of dying.
                    Event::Error(_) => false,
                    _ => false,
                };

                if needs_evaluation {
                    evaluate_and_apply(&app, &conn, root, &atoms, own_window);
                    let _ = conn.flush();
                }
            }
        })
        .expect("failed to spawn fullscreen-watcher thread");
}
