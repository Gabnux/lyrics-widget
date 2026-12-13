#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
};
use crate::config::{Position as ConfigPosition, Size as ConfigSize};
use tauri_plugin_store::StoreExt;

mod player;
mod lyrics;
mod config;
mod window_utils;

use player::{PlayerBackendKind, PlayerEvent, TrackInfo};
use lyrics::{MultiProvider, LyricsData};
use config::{WidgetConfig, default_config, BUILTIN_THEMES};

const STORE_KEY: &str = "config";

#[derive(Clone)]
struct AppState {
    player: Arc<Mutex<Option<PlayerBackendKind>>>,
    lyrics_provider: Arc<MultiProvider>,
    current_track: Arc<Mutex<Option<TrackInfo>>>,
    lyrics_cache: Arc<Mutex<std::collections::HashMap<String, LyricsData>>>,
    config: Arc<Mutex<WidgetConfig>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            player: Arc::new(Mutex::new(None)),
            lyrics_provider: Arc::new(MultiProvider::new()),
            current_track: Arc::new(Mutex::new(None)),
            lyrics_cache: Arc::new(Mutex::new(std::collections::HashMap::new())),
            config: Arc::new(Mutex::new(default_config())),
        }
    }
}

#[tauri::command]
async fn get_current_track(state: State<'_, AppState>) -> Result<Option<TrackInfo>, String> {
    let player = {
        let player_guard = state.player.lock().await;
        player_guard.as_ref().cloned()
    };
    if let Some(player) = player {
        player.get_current_track().await.map_err(|e| e.to_string())
    } else {
        Ok(None)
    }
}

#[tauri::command]
async fn fetch_lyrics(
    state: State<'_, AppState>,
    track: TrackInfo,
) -> Result<Option<LyricsData>, String> {
    let cache_key = track.track_id.clone().unwrap_or_else(|| {
        format!("{}-{}", track.artist, track.title).to_lowercase().replace(' ', "-")
    });

    {
        let cache = state.lyrics_cache.lock().await;
        if let Some(cached) = cache.get(&cache_key) {
            return Ok(Some(cached.clone()));
        }
    }

    let lyrics = state
        .lyrics_provider
        .search(&track)
        .await
        .map_err(|e| e.to_string())?;

    if let Some(ref lyrics_data) = lyrics {
        let mut cache = state.lyrics_cache.lock().await;
        cache.insert(cache_key, lyrics_data.clone());
    }

    Ok(lyrics)
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<WidgetConfig, String> {
    Ok(state.config.lock().await.clone())
}

#[tauri::command]
async fn save_config(
    state: State<'_, AppState>,
    app: AppHandle,
    config: WidgetConfig,
) -> Result<(), String> {
    *state.config.lock().await = config.clone();

    if let Ok(store) = app.store(STORE_KEY) {
        store.set("config", serde_json::to_value(&config).unwrap());
        store.save().map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
async fn update_window_position(
    state: State<'_, AppState>,
    position: tauri::Position,
) -> Result<(), String> {
    let mut config = state.config.lock().await;
    let (x, y) = match position {
        tauri::Position::Physical(pos) => (pos.x as f64, pos.y as f64),
        tauri::Position::Logical(pos) => (pos.x, pos.y),
    };
    config.position = ConfigPosition { x, y };
    Ok(())
}

#[tauri::command]
async fn update_window_size(
    state: State<'_, AppState>,
    size: tauri::Size,
) -> Result<(), String> {
    let mut config = state.config.lock().await;
    let (width, height) = match size {
        tauri::Size::Physical(s) => (s.width as f64, s.height as f64),
        tauri::Size::Logical(s) => (s.width, s.height),
    };
    config.size = ConfigSize { width, height };
    Ok(())
}

#[tauri::command]
async fn set_click_through(
    app: AppHandle,
    enabled: bool,
) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("widget") {
        window.set_ignore_cursor_events(enabled).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn set_always_on_top(
    app: AppHandle,
    enabled: bool,
) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("widget") {
        window.set_always_on_top(enabled).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn set_window_opacity(
    app: AppHandle,
    opacity: f64,
) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("widget") {
        #[cfg(target_os = "windows")]
        {
            use windows::Win32::UI::WindowsAndMessaging::{
                SetWindowLongPtrW, GetWindowLongPtrW, GWL_EXSTYLE, WS_EX_LAYERED,
            };
            use windows::Win32::Foundation::HWND;
            use windows::Win32::Graphics::Gdi::SetLayeredWindowAttributes;
            use windows::Win32::UI::WindowsAndMessaging::LWA_ALPHA;

            let hwnd = window.hwnd().map_err(|e| e.to_string())? as *mut std::ffi::c_void;
            let hwnd = HWND(hwnd as _);

            unsafe {
                let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_LAYERED.0 as isize);
                SetLayeredWindowAttributes(
                    hwnd,
                    0,
                    (opacity * 255.0) as u8,
                    LWA_ALPHA,
                );
            }
        }
        #[cfg(target_os = "macos")]
        {
            use objc::runtime::{Class, Object};
            use objc::{msg_send, sel, sel_impl};

            let ns_window_class = Class::get("NSWindow").unwrap();
            let hwnd = window.ns_window().map_err(|e| e.to_string())? as *mut Object;
            let window_obj = unsafe { &mut *hwnd };

            unsafe {
                let alpha: f64 = opacity;
                let _: () = msg_send![window_obj, setAlphaValue: alpha];
                let _: () = msg_send![window_obj, setOpaque: false];
                let _: () = msg_send![window_obj, setBackgroundColor: {
                    let color_class = Class::get("NSColor").unwrap();
                    let clear_color: *mut Object = msg_send![color_class, clearColor];
                    clear_color
                }];
            }
        }
        #[cfg(target_os = "linux")]
        {
            // Linux transparency handled by compositor
            let _ = window;
            let _ = opacity;
        }
    }
    Ok(())
}

#[tauri::command]
async fn start_drag(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("widget") {
        window.start_dragging().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn toggle_play_pause(state: State<'_, AppState>) -> Result<(), String> {
    let player = {
        let player_guard = state.player.lock().await;
        player_guard.as_ref().cloned()
    };
    if let Some(player) = player {
        player.toggle_play_pause().await.map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}

#[tauri::command]
async fn minimize_widget(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("widget") {
        window.minimize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn open_devtools(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("widget") {
        #[cfg(any(debug_assertions, feature = "devtools"))]
        window.open_devtools();
    }
    Ok(())
}

#[tauri::command]
async fn clear_cache(state: State<'_, AppState>) -> Result<(), String> {
    state.lyrics_cache.lock().await.clear();
    Ok(())
}

#[tauri::command]
async fn reset_all_settings(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    *state.config.lock().await = default_config();
    state.lyrics_cache.lock().await.clear();

    if let Ok(store) = app.store(STORE_KEY) {
        store.clear();
        store.save().map_err(|e| e.to_string())?;
    }

    Ok(())
}

async fn setup_player(app: &AppHandle, state: &AppState) -> Result<(), Box<dyn std::error::Error>> {
    let app_handle = app.clone();

    let player = player::create_backend().map_err(|e| e as Box<dyn std::error::Error>)?;
    let mut player_guard = state.player.lock().await;
    *player_guard = Some(player);

    let player_ref = state.player.clone();
    let current_track_ref = state.current_track.clone();
    let lyrics_cache_ref = state.lyrics_cache.clone();
    let lyrics_provider = state.lyrics_provider.clone();

    tauri::async_runtime::spawn(async move {
        let player = {
            let mut player_guard = player_ref.lock().await;
            player_guard.take()
        };

        if let Some(player) = player {
            let mut event_rx = player.subscribe().await;

            while let Ok(event) = event_rx.recv().await {
                match event {
                    PlayerEvent::TrackChanged(track) => {
                        *current_track_ref.lock().await = track.clone();

                        let _ = app_handle.emit("track-changed", &track);

                        if let Some(track) = track {
                            let cache_key = track.track_id.clone().unwrap_or_else(|| {
                                format!("{}-{}", track.artist, track.title)
                                    .to_lowercase()
                                    .replace(' ', "-")
                            });

                            let cached = {
                                let cache = lyrics_cache_ref.lock().await;
                                cache.get(&cache_key).cloned()
                            };

                            if let Some(lyrics) = cached {
                                let _ = app_handle.emit("lyrics-found", &lyrics);
                            } else {
                                let provider = lyrics_provider.clone();
                                let app_handle = app_handle.clone();
                                let cache_key_clone = cache_key.clone();
                                let lyrics_cache = lyrics_cache_ref.clone();

                                tauri::async_runtime::spawn(async move {
                                    if let Ok(Some(lyrics)) = provider.search(&track).await {
                                        {
                                            let mut cache = lyrics_cache.lock().await;
                                            cache.insert(cache_key_clone, lyrics.clone());
                                        }
                                        let _ = app_handle.emit("lyrics-found", &lyrics);
                                    }
                                });
                            }
                        }
                    }
                    PlayerEvent::PlaybackChanged(playing) => {
                        let _ = app_handle.emit("playback-changed", playing);
                    }
                    PlayerEvent::PositionChanged(position) => {
                        let _ = app_handle.emit("position-changed", position);
                    }
                }
            }
        }
    });

    Ok(())
}

async fn load_config(app: &AppHandle, state: &AppState) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(store) = app.store(STORE_KEY) {
        if let Some(value) = store.get("config") {
            if let Ok(config) = serde_json::from_value::<WidgetConfig>(value) {
                *state.config.lock().await = config;
            }
        }
    }
    Ok(())
}

fn setup_global_shortcut(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Code, Shortcut};

    let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyL);

    app.global_shortcut().register(shortcut)?;

    let show_shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyL);
    app.global_shortcut().on_shortcut(show_shortcut, move |app, _shortcut, _event| {
        if let Some(window) = app.get_webview_window("widget") {
            let _ = window.show();
            let _ = window.set_focus();
        }
    });

    Ok(())
}

fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::menu::{Menu, MenuItem};

    let show_item = MenuItem::with_id(app, "show", "Show Widget", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let reload_item = MenuItem::with_id(app, "reload", "Recarregar Configurações", true, None::<&str>)?;
    let separator = tauri::menu::PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_item, &settings_item, &separator, &reload_item, &quit_item])?;

    tauri::tray::TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("widget") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "settings" => {
                if app.get_webview_window("settings").is_none() {
                    let _ = WebviewWindowBuilder::new(
                        app,
                        "settings",
                        WebviewUrl::App("/settings".into()),
                    )
                    .title("Lyrics Widget - Settings")
                    .inner_size(520.0, 600.0)
                    .min_inner_size(480.0, 500.0)
                    .resizable(true)
                    .decorations(true)
                    .center()
                    .build();
                } else if let Some(window) = app.get_webview_window("settings") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "reload" => {
                let app_handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    reload_config(&app_handle).await;
                });
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}

async fn reload_config(app: &AppHandle) {
    use crate::config::{default_config, WidgetConfig};
    use tauri_plugin_store::StoreExt;

    // Reload config from store
    let config: WidgetConfig = if let Ok(store) = app.store(STORE_KEY) {
        if let Some(value) = store.get("config") {
            serde_json::from_value(value).unwrap_or_else(|_| default_config())
        } else {
            default_config()
        }
    } else {
        default_config()
    };

    // Update state
    if let Some(state) = app.try_state::<crate::AppState>() {
        *state.config.lock().await = config.clone();
    }

    // Apply window settings
    if let Some(window) = app.get_webview_window("widget") {
        let _ = window.set_always_on_top(config.always_on_top);
        let _ = window.set_ignore_cursor_events(config.click_through);

        // Restore position and size
        let _ = window.set_position(tauri::Position::Physical(
            tauri::PhysicalPosition::new(config.position.x as i32, config.position.y as i32)
        ));
        let _ = window.set_size(tauri::Size::Physical(
            tauri::PhysicalSize::new(config.size.width as u32, config.size.height as u32)
        ));
    }

    // Apply theme (opacity, colors, etc.)
    apply_window_opacity(app, &config);
    apply_theme(app, &config);

    // Notify frontend to reload
    let _ = app.emit("config-reloaded", &config);
}

fn apply_theme(_app: &AppHandle, config: &WidgetConfig) {
    let _theme = config.custom_theme.as_ref().or_else(|| BUILTIN_THEMES.get(&config.theme));

    // Note: CSS variables are applied via frontend, but we emit event for it
    // The frontend listens for "config-reloaded" and applies theme
    if _theme.is_some() {
        // Theme will be applied by frontend via config-reloaded event
    }
}

fn apply_window_opacity(app: &AppHandle, config: &WidgetConfig) {
    if let Some(window) = app.get_webview_window("widget") {
        let opacity = config.custom_theme.as_ref().map(|t| t.opacity as f64)
            .or_else(|| BUILTIN_THEMES.get(&config.theme).map(|t| t.opacity as f64))
            .unwrap_or(0.95);

        #[cfg(target_os = "windows")]
        {
            use windows::Win32::UI::WindowsAndMessaging::{
                SetWindowLongPtrW, GetWindowLongPtrW, GWL_EXSTYLE, WS_EX_LAYERED,
            };
            use windows::Win32::Foundation::HWND;
            use windows::Win32::Graphics::Gdi::SetLayeredWindowAttributes;
            use windows::Win32::UI::WindowsAndMessaging::LWA_ALPHA;

            let hwnd = window.hwnd().map_err(|e| e.to_string()).ok();
            if let Some(hwnd) = hwnd {
                let hwnd = hwnd as *mut std::ffi::c_void;
                let hwnd = HWND(hwnd as _);

                unsafe {
                    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_LAYERED.0 as isize);
                    SetLayeredWindowAttributes(
                        hwnd,
                        0,
                        (opacity * 255.0) as u8,
                        LWA_ALPHA,
                    );
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            use objc::runtime::{Class, Object};
            use objc::{msg_send, sel, sel_impl};

            let ns_window_class = Class::get("NSWindow").unwrap();
            let hwnd = window.ns_window().map_err(|e| e.to_string()).ok();
            if let Some(hwnd) = hwnd {
                let window_obj = unsafe { &mut *(hwnd as *mut Object) };

                unsafe {
                    let alpha: f64 = opacity;
                    let _: () = msg_send![window_obj, setAlphaValue: alpha];
                    let _: () = msg_send![window_obj, setOpaque: false];
                    let _: () = msg_send![window_obj, setBackgroundColor: {
                        let color_class = Class::get("NSColor").unwrap();
                        let clear_color: *mut Object = msg_send![color_class, clearColor];
                        clear_color
                    }];
                }
            }
        }
        #[cfg(target_os = "linux")]
        {
            // Linux transparency handled by compositor
            let _ = window;
            let _ = opacity;
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_clipboard::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_positioner::init())
        .manage(AppState::default())
        .setup(|app| {
            eprintln!("MAIN: Setup function started - BEFORE env_logger");
            env_logger::init();
            eprintln!("MAIN: Setup function started - AFTER env_logger");
            log::error!("MAIN: Setup function started - log::error");

            let app_handle = app.handle();
            let state = app.state::<AppState>();

            tauri::async_runtime::block_on(async move {
                load_config(&app_handle, &state).await?;
                setup_player(&app_handle, &state).await?;
                setup_tray(&app_handle)?;
                setup_global_shortcut(&app_handle)?;

                let config = state.config.lock().await.clone();
                if let Some(window) = app_handle.get_webview_window("widget") {
                    eprintln!("MAIN: Widget window found, showing...");
                    let _ = window.set_always_on_top(config.always_on_top);
                    let _ = window.set_ignore_cursor_events(config.click_through);
                    // Show the widget window
                    let result = window.show();
                    eprintln!("MAIN: window.show() result: {:?}", result);
                } else {
                    eprintln!("MAIN: Widget window NOT found!");
                }

                let app_handle_clone = app_handle.clone();
                let config_clone = config.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(100));
                    apply_window_opacity(&app_handle_clone, &config_clone);
                });

                Ok(())
            })
        })
        .on_window_event(|window, event| {
            if window.label() == "widget" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_current_track,
            fetch_lyrics,
            get_config,
            save_config,
            update_window_position,
            update_window_size,
            set_click_through,
            set_always_on_top,
            set_window_opacity,
            start_drag,
            toggle_play_pause,
            minimize_widget,
            open_devtools,
            clear_cache,
            reset_all_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}