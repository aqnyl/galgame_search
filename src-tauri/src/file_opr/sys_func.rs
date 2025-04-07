// 引入 AppHandle 和 Manager trait 以便操作窗口
use tauri::{AppHandle, Manager};

// 定义最小化窗口的命令
#[tauri::command]
pub fn minimize_window(app_handle: AppHandle) -> Result<(), String> {
    println!("Rust: 收到 minimize_window 请求");
    match app_handle.get_webview_window("main") {
        Some(window) => match window.minimize() {
            Ok(_) => {
                println!("Rust: 主窗口已最小化");
                Ok(())
            }
            Err(e) => {
                let err_msg = format!("Rust: 最小化主窗口失败: {}", e);
                eprintln!("{}", err_msg);
                Err(err_msg)
            }
        },
        None => {
            let err_msg = "Rust: 未找到标签为 'main' 的主窗口".to_string();
            eprintln!("{}", err_msg);
            Err(err_msg)
        }
    }
}

// 定义切换窗口最大化状态的命令
#[tauri::command]
pub fn toggle_maximize_window(app_handle: AppHandle) -> Result<(), String> {
    println!("Rust: 收到 toggle_maximize_window 请求");
    match app_handle.get_webview_window("main") {
        Some(window) => {
            // 检查窗口是否已最大化
            match window.is_maximized() {
                Ok(true) => {
                    // 如果已最大化，则取消最大化
                    match window.unmaximize() {
                        Ok(_) => {
                            println!("Rust: 主窗口已取消最大化");
                            Ok(())
                        }
                        Err(e) => {
                            let err_msg = format!("Rust: 取消最大化主窗口失败: {}", e);
                            eprintln!("{}", err_msg);
                            Err(err_msg)
                        }
                    }
                }
                Ok(false) => {
                    // 如果未最大化，则最大化
                    match window.maximize() {
                        Ok(_) => {
                            println!("Rust: 主窗口已最大化");
                            Ok(())
                        }
                        Err(e) => {
                            let err_msg = format!("Rust: 最大化主窗口失败: {}", e);
                            eprintln!("{}", err_msg);
                            Err(err_msg)
                        }
                    }
                }
                Err(e) => {
                    // 处理检查最大化状态时发生的错误
                    let err_msg = format!("Rust: 检查主窗口最大化状态失败: {}", e);
                    eprintln!("{}", err_msg);
                    Err(err_msg)
                }
            }
        },
        None => {
            let err_msg = "Rust: 未找到标签为 'main' 的主窗口".to_string();
            eprintln!("{}", err_msg);
            Err(err_msg)
        }
    }
}

// 定义关闭应用的命令
#[tauri::command]
pub fn close_application(app_handle: AppHandle) -> Result<(), String> {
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
