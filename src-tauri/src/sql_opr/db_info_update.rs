use rusqlite::{Connection, Result as SqlResult, params, OptionalExtension, Error as RusqliteError};
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo}; // 引入获取配置的方法和结构体
use std::path::Path;
use serde::Serialize; // 引入 Serialize

/// 用于 check_image_exist 返回的结构体
#[derive(Serialize, Debug, Default)]
pub struct ImageCheckResult {
    pub full_path: Option<String>,
    pub exists: bool,
}

/// 获取存储在 basic_info 表中的 image_path。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
///
/// # Returns
///
/// 返回一个包含当前 image_path (如果存在) 的 `Result`。
#[tauri::command]
pub fn get_image_path(app_handle: AppHandle) -> Result<Option<String>, String> {
    // 1. 获取数据库路径
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    // 2. 连接数据库
    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    // 3. 查询 image_path
    conn.query_row(
        "SELECT image_path FROM basic_info WHERE id = 1", // 假设配置信息总是在 id=1 的行
        [],
        |row| row.get(0)
    )
    .optional() // 处理可能没有行或查询结果为 NULL 的情况
    .map_err(|e| format!("查询图片路径失败: {}", e))
}

/// 更新存储在 basic_info 表中的 image_path。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `new_path` - 新的图片存储路径。
///
/// # Returns
///
/// 返回一个空的 `Result` 表示成功或失败。
#[tauri::command]
pub fn update_image_path(app_handle: AppHandle, new_path: String) -> Result<(), String> {
    // 0. 验证路径是否存在且是目录
    let path = Path::new(&new_path);
    if !path.exists() {
        return Err(format!("提供的路径不存在: {}", new_path));
    }
    if !path.is_dir() {
         return Err(format!("提供的路径不是一个有效的目录: {}", new_path));
    }

    // 1. 获取数据库路径
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    // 2. 连接数据库
    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    // 3. 执行更新或插入操作
    // 使用 INSERT OR REPLACE 确保即使 id=1 的行不存在也能插入，如果存在则更新
    // 或者使用 UPSERT (SQLite 3.24.0+)
    // ON CONFLICT(id) DO UPDATE SET image_path = excluded.image_path;
    conn.execute(
        "INSERT OR REPLACE INTO basic_info (id, image_path) VALUES (1, ?1)",
        params![new_path],
    )
    .map_err(|e| format!("更新图片路径失败: {}", e))?;

    Ok(())
}

/// 检查指定游戏的图片是否存在。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 要检查的游戏 ID。
///
/// # Returns
///
/// 返回包含图片完整路径和存在状态的 `ImageCheckResult`。
#[tauri::command]
pub fn check_image_exist(app_handle: AppHandle, game_id: i64) -> Result<ImageCheckResult, String> {
    // 1. 获取数据库路径
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    // 2. 连接数据库
    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    // 3. 查询 image_path from basic_info (id=1)
    let image_base_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info WHERE id = 1",
        [],
        |row| row.get(0),
    ).optional().map_err(|e| format!("查询 basic_info image_path 失败: {}", e))?;

    // 4. 查询 image_name from galgame_info for the game_id
    let image_name: Option<String> = conn.query_row(
        "SELECT image_name FROM galgame_info WHERE id = ?1",
        params![game_id],
        |row| row.get(0),
    ).optional().map_err(|e| format!("查询 galgame_info image_name (ID: {}) 失败: {}", game_id, e))?;

    // 5. 拼接路径并检查
    let mut result = ImageCheckResult::default();
    if let (Some(base_path_str), Some(name_str)) = (image_base_path, image_name) {
         if !base_path_str.trim().is_empty() && !name_str.trim().is_empty() {
            let base_path = Path::new(&base_path_str);
            let full_path = base_path.join(&name_str);
            result.full_path = Some(full_path.to_string_lossy().to_string());
            result.exists = full_path.exists();
        }
    }

    Ok(result)
}
