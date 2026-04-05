use tauri::{
    Manager,
    menu::{MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_nspanel::{
    tauri_panel, CollectionBehavior, ManagerExt, PanelLevel, StyleMask, WebviewWindowExt,
};
use tauri_plugin_positioner::{Position, WindowExt};

mod cookies;
mod usage;

#[tauri::command]
fn resize_window(app: tauri::AppHandle, height: f64) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_size(tauri::LogicalSize::new(280.0, height));
    }
}

tauri_panel! {
    panel!(MenuBarPanel {
        config: {
            can_become_key_window: true,
            is_floating_panel: true
        }
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_nspanel::init())
        .plugin(tauri_plugin_positioner::init())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            let _ = app
                .handle()
                .set_activation_policy(tauri::ActivationPolicy::Accessory);

            let quit_item = MenuItemBuilder::with_id("quit", "Quit")
                .build(app)?;
            let tray_menu = MenuBuilder::new(app)
                .item(&quit_item)
                .build()?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .icon_as_template(true)
                .tooltip("Claude Code Usage")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    if event.id() == "quit" {
                        app.exit(0);
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    tauri_plugin_positioner::on_tray_event(tray.app_handle(), &event);

                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(panel) = app.get_webview_panel("main").ok() {
                            if panel.is_visible() {
                                panel.hide();
                            } else {
                                if let Some(window) = app.get_webview_window("main") {
                                    let _ = window.move_window(Position::TrayCenter);
                                }
                                panel.show();
                                panel.make_key_window();
                            }
                        }
                    }
                })
                .build(app)?;

            // Convert the window to an NSPanel
            let window = app.get_webview_window("main").unwrap();
            let panel = window.to_panel::<MenuBarPanel>().unwrap();

            // Set floating level so it appears above other windows
            panel.set_level(PanelLevel::Floating.value());

            // NonactivatingPanel prevents the app from stealing focus from fullscreen apps
            panel.set_style_mask(StyleMask::empty().nonactivating_panel().into());

            // Allow the panel to appear over fullscreen apps and on all spaces
            panel.set_collection_behavior(
                CollectionBehavior::new()
                    .full_screen_auxiliary()
                    .can_join_all_spaces()
                    .into(),
            );

            // Hide panel when it loses focus
            let handle = app.handle().clone();
            let window = app.get_webview_window("main").unwrap();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::Focused(false) = event {
                    if let Ok(panel) = handle.get_webview_panel("main") {
                        panel.hide();
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![usage::fetch_usage, resize_window])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
