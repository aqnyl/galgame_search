// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod file_opr;

// 引入新的命令
use file_opr::parse::{check_toml, get_toml_info, init_sqlite, update_toml};
// 新增：引入 sql_opr 模块及其命令
use file_opr::sql_opr::{get_paginated_games, get_paginated_games_names};
// 引入 AppHandle 和 Manager trait 以便操作窗口
use tauri::{AppHandle, Manager};

// 新增：定义一个可以从前端调用的 Tauri 命令
#[tauri::command]
fn get_backend_message() -> String {
    // 这个函数将返回一个简单的字符串消息
    "这是来自 Rust 后端的测试消息!".to_string()
}

// 新增：定义关闭应用的命令
#[tauri::command]
fn close_application(app_handle: AppHandle) -> Result<(), String> {
    println!("Rust: 收到 close_application 请求");
    // 获取主窗口（默认标签为 "main"）并关闭它
    // 如果你的窗口标签不是 "main"，请修改这里的字符串
    match app_handle.get_webview_window("main") {
        Some(window) => {
            match window.close() {
                Ok(_) => {
                    println!("Rust: 主窗口已关闭");
                    Ok(()) // 返回成功
                }
                Err(e) => {
                    let err_msg = format!("Rust: 关闭主窗口失败: {}", e);
                    eprintln!("{}", err_msg);
                    Err(err_msg) // 返回错误信息
                }
            }
        }
        None => {
            let err_msg = "Rust: 未找到标签为 'main' 的主窗口".to_string();
            eprintln!("{}", err_msg);
            Err(err_msg) // 返回错误信息
        }
    }
}

fn main() {
    // 修改：使用 Tauri Builder 来构建和运行应用
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // 修改：注册我们定义的命令，使其可以被前端调用
        .invoke_handler(tauri::generate_handler![
            get_backend_message,
            check_toml,
            init_sqlite,
            close_application,
            get_toml_info,
            update_toml,
            // 新增：注册分页获取游戏的命令
            get_paginated_games,
            get_paginated_games_names
        ])
        .run(tauri::generate_context!())
        .expect("运行 Tauri 应用时出错");
    // 删除：旧的 galgame_search_lib::run() 调用
    // galgame_search_lib::run()
}
