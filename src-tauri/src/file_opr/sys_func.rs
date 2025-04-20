// 引入 AppHandle 和 Manager trait 以便操作窗口
use tauri::{AppHandle, Manager};
// 引入 Path 和 Command 用于文件系统操作和执行外部命令
use std::path::Path;
use std::process::Command;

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

// 定义打开指定路径（或其父目录）的命令
#[tauri::command]
pub fn open_folder(path_str: String) -> Result<(), String> {
    println!("Rust: 收到 open_folder 请求，路径: {}", path_str);
    let path = Path::new(&path_str);

    // 检查路径是否存在
    if !path.exists() {
        let err_msg = format!("Rust: 路径不存在: {}", path_str);
        eprintln!("{}", err_msg);
        return Err(err_msg);
    }

    // 确定要打开的路径：如果是文件，则获取其父目录；如果是目录，则直接使用
    let target_path = if path.is_file() {
        path.parent().ok_or_else(|| {
            let err_msg = format!("Rust: 无法获取文件 '{}' 的父目录", path_str);
            eprintln!("{}", err_msg);
            err_msg
        })?
    } else if path.is_dir() {
        path
    } else {
        // 既不是文件也不是目录（可能是符号链接等，但也可能是无效路径）
        let err_msg = format!("Rust: 路径 '{}' 不是有效的文件或目录", path_str);
        eprintln!("{}", err_msg);
        return Err(err_msg);
    };

    // 将 Path 转换为 &str 以便传递给 Command
    let target_path_str = target_path.to_str().ok_or_else(|| {
        let err_msg = format!("Rust: 路径包含无效的 UTF-8 字符: {:?}", target_path);
        eprintln!("{}", err_msg);
        err_msg
    })?;

    println!("Rust: 准备打开目标路径: {}", target_path_str);

    // 根据操作系统执行不同的命令来打开目录
    let result = if cfg!(target_os = "windows") {
        Command::new("explorer")
            .arg(target_path_str)
            .spawn() // 使用 spawn 而不是 status 或 output，因为我们只想启动它
    } else if cfg!(target_os = "macos") {
        Command::new("open")
            .arg(target_path_str)
            .spawn()
    } else if cfg!(target_os = "linux") {
        Command::new("xdg-open")
            .arg(target_path_str)
            .spawn()
    } else {
        // 不支持的操作系统
        let err_msg = "Rust: 不支持的操作系统".to_string();
        eprintln!("{}", err_msg);
        return Err(err_msg);
    };

    // 处理命令执行结果
    match result {
        Ok(_) => {
            println!("Rust: 成功启动命令打开路径: {}", target_path_str);
            Ok(())
        }
        Err(e) => {
            let err_msg = format!("Rust: 执行打开命令失败: {}", e);
            eprintln!("{}", err_msg);
            Err(err_msg)
        }
    }
}
