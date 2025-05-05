// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// 引入的模块
mod file_opr;
mod sql_opr;

// 引入新的命令
use file_opr::parse::{check_toml, get_toml_info, init_sqlite, update_toml};
// 从新的 sys_func 模块导入窗口操作命令和打开文件夹命令
use file_opr::sys_func::{close_application, minimize_window, open_folder, toggle_maximize_window};
use sql_opr::galgame_get::{get_paginated_games, get_paginated_games_names, get_game_details_by_id, advanced_search_games};
// 新增：引入 galgame_update 模块的命令
use sql_opr::galgame_update::{insert_galgame_info, update_galgame_info, update_galgame_update_info, get_recommend_backup_name, delete_game};
// 新增：引入 galgame_file_parse 模块的命令
use sql_opr::galgame_file_parse::{file_parse_galgame, file_parse_backup_info, file_parse_image};
// 新增：引入 db_info_update 模块的命令
use sql_opr::db_info_update::{get_image_path, update_image_path, check_image_exist};
// 引入 AppHandle 和 Manager trait 以便操作窗口
use tauri::{WebviewWindowBuilder, WebviewUrl};

fn main() {
    tauri::Builder::default()
        // 新增：使用 setup 钩子来配置窗口
        .setup(|app| {
            // 创建主窗口构建器
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("galgame_search") // 设置窗口标题
                .inner_size(1200.0, 800.0) // 修改窗口初始大小为 1200x800
                .decorations(false) // 禁用窗口装饰（边框和标题栏）
                .drag_and_drop(true)
                .build()?; // 构建窗口，如果失败则返回错误
            // 设置窗口最小尺寸为 830x630 逻辑像素
            window.set_min_size(Some(tauri::LogicalSize::new(830.0, 630.0)))?;
            Ok(()) // 表示 setup 成功
        })
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            check_toml,
            init_sqlite,
            close_application, // 现在从 file_opr::sys_func 导入
            get_toml_info,
            update_toml,
            get_paginated_games,
            get_paginated_games_names,
            minimize_window, // 现在从 file_opr::sys_func 导入
            toggle_maximize_window, // 现在从 file_opr::sys_func 导入
            // 新增的命令
            insert_galgame_info,
            update_galgame_info,
            update_galgame_update_info,
            // 新增的解析命令
            file_parse_galgame,
            file_parse_backup_info,
            file_parse_image,
            // 新增的数据库信息命令
            get_image_path,
            update_image_path,
            // 新增的根据 ID 获取详情的命令
            get_game_details_by_id,
            // 新增的打开文件夹命令
            open_folder,
            // 新增的推荐名称、图片检查和删除命令
            get_recommend_backup_name,
            check_image_exist,
            delete_game,
            // 新增：注册高级搜索命令
            advanced_search_games,
        ])
        .run(tauri::generate_context!())
        .expect("运行 Tauri 应用时出错");
}
