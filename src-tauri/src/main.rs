#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, WebviewWindow, WebviewWindowBuilder, WebviewUrl};
use std::sync::Mutex;

struct BrowserState {
    view_window: Mutex<Option<WebviewWindow>>,
}

#[tauri::command]
fn navigate_browser(app_handle: tauri::AppHandle, url: String, state: tauri::State<'_, BrowserState>) {
    println!("RUST: Received navigation request for {}", url);
    
    let mut view = match state.view_window.lock() {
        Ok(guard) => guard,
        Err(_) => {
            println!("RUST ERROR: Could not lock state mutex");
            return;
        }
    };

    if view.is_none() {
        println!("RUST: Creating new Content Window...");
        
        let main_window = match app_handle.get_webview_window("main") {
            Some(w) => w,
            None => {
                println!("RUST ERROR: Main window not found!");
                return;
            }
        };

        let main_pos = main_window.outer_position().unwrap_or(tauri::PhysicalPosition { x: 0, y: 0 });
        let main_size = main_window.inner_size().unwrap_or(tauri::PhysicalSize { width: 800, height: 600 });
        
        // Force Google if URL fails parsing
        let safe_url = url.parse().unwrap_or_else(|_| "https://www.google.com".parse().unwrap());

        let child = WebviewWindowBuilder::new(
            &app_handle,
            "content_view",
            WebviewUrl::External(safe_url)
        )
        .title("Aura Content")
        .decorations(false)
        .transparent(false)
        // Ensure it has a size and is visible
        .inner_size(main_size.width as f64, (main_size.height - 80) as f64)
        .position(main_pos.x as f64, main_pos.y as f64 + 80.0)
        .skip_taskbar(true)
        .build();

        match child {
            Ok(win) => {
                println!("RUST: Content Window Spawned Successfully.");
                *view = Some(win);
            },
            Err(e) => println!("RUST ERROR: Failed to spawn window: {}", e),
        }
    } else {
        println!("RUST: Window exists. Updating location.");
        if let Some(win) = view.as_ref() {
            let _ = win.eval(&format!("window.location.href = '{}'", url));
        }
    }
}

#[tauri::command]
fn resize_browser(app_handle: tauri::AppHandle, width: f64, height: f64, x: f64, y: f64, state: tauri::State<'_, BrowserState>) {
    // Silent update
    let view = match state.view_window.lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };

    if let Some(view_window) = view.as_ref() {
        if let Some(main_window) = app_handle.get_webview_window("main") {
            if let Ok(main_pos) = main_window.outer_position() {
                let new_x = main_pos.x + x as i32;
                let new_y = main_pos.y + y as i32;
                let _ = view_window.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x: new_x, y: new_y }));
                let _ = view_window.set_size(tauri::Size::Physical(tauri::PhysicalSize { width: width as u32, height: height as u32 }));
            }
        }
    }
}

#[tauri::command]
fn go_back_browser(state: tauri::State<'_, BrowserState>) {
    if let Ok(view) = state.view_window.lock() {
        if let Some(win) = view.as_ref() {
            let _ = win.eval("window.history.back()");
        }
    }
}

#[tauri::command]
fn go_forward_browser(state: tauri::State<'_, BrowserState>) {
    if let Ok(view) = state.view_window.lock() {
        if let Some(win) = view.as_ref() {
            let _ = win.eval("window.history.forward()");
        }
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
            resize_browser,
            go_back_browser,
            go_forward_browser
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}