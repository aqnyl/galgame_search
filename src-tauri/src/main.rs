// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// 引入的模块
mod file_opr;
mod sql_opr;

// 引入新的命令
use file_opr::parse::{check_toml, get_toml_info, init_sqlite, update_toml};
// 从新的 sys_func 模块导入窗口操作命令和打开文件夹命令
use file_opr::sys_func::{close_application, minimize_window, open_folder, toggle_maximize_window};

// 更新：从 sql_opr::galgame_info 模块导入与 galgame 信息获取和更新相关的命令
use sql_opr::galgame_info::{
    // 原 galgame_get 中的函数 (现在通过 galgame_info 模块访问)
    handle_get_galgame_info::{
        get_paginated_games, 
        get_paginated_games_names, 
        get_game_details_by_id, 
        advanced_search_games,
    },
    // 原 galgame_update 中的函数 (现在通过 galgame_info 模块访问)
    handle_update_galgame_info::{
        insert_galgame_info, 
        update_galgame_info, 
        update_galgame_update_info, 
        get_recommend_backup_name, 
        delete_game
    },
    // 新增：从 handle_dataanalysis 导入函数
    handle_dataanalysis::{get_tag_game_count, get_develop_game_count},
};

// 引入 galgame_file_parse 模块的命令
use sql_opr::galgame_file_parse::{file_parse_galgame, file_parse_backup_info, file_parse_image};
// 引入 db_info_update 模块的命令
use sql_opr::db_info_update::{get_image_path, update_image_path, check_image_exist};

// --- 新增：引入 handle_game_tag_table 和 handle_develops_table 中的命令 ---
use sql_opr::handle_game_tag_table::{
    check_tag_name_exists,
    add_tag,
    get_game_tag_ids,
    alter_game_tag,
    get_game_tag_names,
    get_all_tag_names,
};
use sql_opr::handle_develops_table::{
    get_game_develop_id,
    add_develop,
    check_develop_exists,
    alter_game_develop,
    get_game_develop_name,
};
// --- 结束新增引入 ---

// 引入 AppHandle 和 Manager trait 以便操作窗口
use tauri::{WebviewWindowBuilder, WebviewUrl}; // Manager 已通过 AppHandle 间接可用

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("galgame_search")
                .inner_size(1200.0, 800.0)
                .decorations(false)
                .drag_and_drop(true) // 假设您需要这个功能
                .build()?;
            window.set_min_size(Some(tauri::LogicalSize::new(830.0, 630.0)))?;
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            check_toml,
            init_sqlite,
            close_application,
            get_toml_info,
            update_toml,
            
            // 从 sql_opr::galgame_info 导入的函数
            get_paginated_games,
            get_paginated_games_names,
            get_game_details_by_id,
            advanced_search_games,
            insert_galgame_info,
            update_galgame_info,
            update_galgame_update_info,
            get_recommend_backup_name,
            delete_game,
            
            // 其他模块的函数
            minimize_window,
            toggle_maximize_window,
            file_parse_galgame,
            file_parse_backup_info,
            file_parse_image,
            get_image_path,
            update_image_path,
            check_image_exist,
            open_folder,

            // --- 新增：注册来自 handle_game_tag_table 的命令 ---
            check_tag_name_exists,
            add_tag,
            get_game_tag_ids,
            alter_game_tag,
            get_game_tag_names,
            get_all_tag_names,
            // --- 结束新增 ---

            // --- 新增：注册来自 handle_develops_table 的命令 ---
            get_game_develop_id,
            add_develop,
            check_develop_exists,
            alter_game_develop,
            get_game_develop_name,
            // --- 结束新增 ---

            // --- 新增：注册来自 handle_dataanalysis 的命令 ---
            get_tag_game_count,
            get_develop_game_count
            // --- 结束新增 ---
        ])
        .run(tauri::generate_context!())
        .expect("运行 Tauri 应用时出错");
}
