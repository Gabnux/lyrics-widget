use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub fn create_settings_window(app: &AppHandle) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if app.get_webview_window("settings").is_none() {
        WebviewWindowBuilder::new(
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
        .build()?;
    } else if let Some(window) = app.get_webview_window("settings") {
        window.show()?;
        window.set_focus()?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn enable_blur_behind(window: &tauri::WebviewWindow) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::Win32::Foundation::*;
    use windows::Win32::Graphics::Dwm::*;

    let hwnd = window.hwnd()? as *mut std::ffi::c_void;
    let hwnd = HWND(hwnd as _);

    unsafe {
        let mut blur = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
            fEnable: true,
            hRgnBlur: HRGN(0),
            fTransitionOnMaximized: false,
        };
        DwmEnableBlurBehindWindow(hwnd, &blur)?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn set_window_background_blur(window: &tauri::WebviewWindow, radius: f64) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use objc::runtime::{Class, Object};
    use objc::{msg_send, sel, sel_impl};
    use core_foundation::base::TCFType;

    let ns_window = window.ns_window()? as *mut Object;
    let window_obj = unsafe { &mut *ns_window };

    unsafe {
        let visual_effect_class = Class::get("NSVisualEffectView").unwrap();
        let visual_effect: *mut Object = msg_send![visual_effect_class, alloc];
        let visual_effect: *mut Object = msg_send![visual_effect, initWithFrame:
            { let rect = msg_send![window_obj, frame]; rect }
        ];

        let _: () = msg_send![visual_effect, setBlendingMode: 1]; // NSVisualEffectBlendingModeBehindWindow
        let _: () = msg_send![visual_effect, setState: 1]; // NSVisualEffectStateActive
        let _: () = msg_send![visual_effect, setMaterial: 2]; // NSVisualEffectMaterialHudWindow

        let content_view: *mut Object = msg_send![window_obj, contentView];
        let _: () = msg_send![content_view, addSubview: visual_effect positioned: 0 relativeTo: 0];
    }
    Ok(())
}

// Linux: Tauri already handles window positioning via positioner plugin
#[cfg(target_os = "linux")]
pub fn set_window_type_dock(_window: &tauri::WebviewWindow) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    Ok(())
}
