#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, WebviewWindow, WebviewWindowBuilder, WebviewUrl, LogicalPosition, LogicalSize};
use std::sync::Mutex;

struct BrowserState {
    view_window: Mutex<Option<WebviewWindow>>,
}

#[tauri::command]
fn navigate_browser(app_handle: tauri::AppHandle, url: String, state: tauri::State<'_, BrowserState>) {
    println!("RUST: Navigation Request -> {}", url);
    let mut view = state.view_window.lock().unwrap();

    if view.is_none() {
        println!("RUST: Spawning Child Window...");
        
        if let Some(main_window) = app_handle.get_webview_window("main") {
            // FIX: Default to Google
            let safe_url = url.parse().unwrap_or_else(|_| "https://www.google.com".parse().unwrap());

            // Get main window size to fill the rest
            let size = main_window.inner_size().unwrap();
            
            // Create the child window attached to "main"
            let child_result = WebviewWindowBuilder::new(
                &app_handle,
                "content_view",
                WebviewUrl::External(safe_url)
            )
            .title("Content")
            .decorations(false)
            .transparent(false)
            // CRITICAL: Set the parent to the main window
            .parent(&main_window) 
            .build();

            match child_result {
                Ok(child) => {
                    println!("RUST: Child Window Attached!");
                    // Initial sizing: Start below the top bar (approx 80px down)
                    let _ = child.set_position(LogicalPosition::new(0.0, 80.0));
                    let _ = child.set_size(LogicalSize::new(size.width as f64, (size.height - 80) as f64));
                    *view = Some(child);
                },
                Err(e) => println!("RUST ERROR: Failed to attach child: {}", e),
            }
        }
    } else {
        println!("RUST: Updating Child URL...");
        if let Some(win) = view.as_ref() {
            let _ = win.eval(&format!("window.location.href = '{}'", url));
        }
    }
}

// SIMPLIFIED RESIZER: Now we only need to update Size, not Position (since it's attached)
#[tauri::command]
fn resize_browser(_app_handle: tauri::AppHandle, width: f64, height: f64, _x: f64, _y: f64, state: tauri::State<'_, BrowserState>) {
    let view = state.view_window.lock().unwrap();
    if let Some(win) = view.as_ref() {
        // We only update size. Position is relative to parent (0, 80)
        let _ = win.set_size(LogicalSize::new(width, height));
    }
}

#[tauri::command]
fn go_back_browser(state: tauri::State<'_, BrowserState>) {
    if let Some(win) = state.view_window.lock().unwrap().as_ref() {
        let _ = win.eval("window.history.back()");
    }
}

#[tauri::command]
fn go_forward_browser(state: tauri::State<'_, BrowserState>) {
    if let Some(win) = state.view_window.lock().unwrap().as_ref() {
        let _ = win.eval("window.history.forward()");
    }
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Aura System Online. Welcome, {}!", name)
}

fn main() {
    tauri::Builder::default()
        .manage(BrowserState { view_window: Mutex::new(None) })
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet, 
            navigate_browser, 
            resize_browser, // Still needed for window resizing events
            go_back_browser,
            go_forward_browser
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}