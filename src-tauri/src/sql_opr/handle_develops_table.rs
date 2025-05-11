use rusqlite::{params, Connection, Result as SqlResult, OptionalExtension};
use tauri::AppHandle;
use std::path::Path;
use crate::file_opr::parse::{get_toml_info, TomlInfo}; // 引入获取配置的方法和结构体

/// 获取指定游戏的 develop_id
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 游戏的 ID。
///
/// # Returns
///
/// 成功时返回 `Ok(Some(develop_id))` 或 `Ok(None)` (如果游戏没有 develop_id)，失败时返回错误信息字符串。
#[tauri::command]
pub fn get_game_develop_id(app_handle: AppHandle, game_id: i64) -> Result<Option<i64>, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let mut stmt = conn
        .prepare("SELECT develop_id FROM galgame_info WHERE id = ?1")
        .map_err(|e| format!("准备查询 develop_id 失败: {}", e))?;

    let develop_id_option: Option<i64> = stmt
        .query_row(params![game_id], |row| row.get(0))
        .optional() // 处理可能没有找到行或者 develop_id 为 NULL 的情况
        .map_err(|e| format!("执行查询 develop_id 失败: {}", e))?;

    Ok(develop_id_option)
}

/// 添加新的 develop 到 develops_table
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `develop_name` - 要添加的开发商名称。
///
/// # Returns
///
/// 成功时返回新插入开发商的 `develop_id`，失败时返回错误信息字符串 (例如开发商名称已存在)。
#[tauri::command]
pub fn add_develop(app_handle: AppHandle, develop_name: String) -> Result<i64, String> {
    if develop_name.trim().is_empty() {
        return Err("开发商名称不能为空".to_string());
    }
    if develop_name == "其他/未知" { // 特殊值，通常由系统处理或用户明确选择
        // 可以选择允许添加，或者提示用户这是一个特殊值
    }

    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let mut conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    // UNIQUE 约束会在插入重复 develop_name 时导致错误
    match conn.execute(
        "INSERT INTO develops_table (develop_name) VALUES (?1)",
        params![develop_name],
    ) {
        Ok(_) => Ok(conn.last_insert_rowid()),
        Err(e) => {
            if e.to_string().contains("UNIQUE constraint failed: develops_table.develop_name") {
                Err(format!("添加开发商失败: 开发商名称 '{}' 已存在", develop_name))
            } else {
                Err(format!("添加开发商 '{}' 失败: {}", develop_name, e))
            }
        }
    }
}

/// 检查 develops_table 是否有这个开发商名称
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `develop_name` - 要检查的开发商名称。
///
/// # Returns
///
/// 成功时返回 `Ok(true)` (存在) 或 `Ok(false)` (不存在)，失败时返回错误信息字符串。
#[tauri::command]
pub fn check_develop_exists(app_handle: AppHandle, develop_name: String) -> Result<bool, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let mut stmt = conn
        .prepare("SELECT 1 FROM develops_table WHERE develop_name = ?1 LIMIT 1")
        .map_err(|e| format!("准备查询 develop_name 失败: {}", e))?;

    let exists = stmt
        .exists(params![develop_name])
        .map_err(|e| format!("执行查询 develop_name 失败: {}", e))?;

    Ok(exists)
}

/// 更新游戏的 develop_id
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 要更新的游戏的 ID。
/// * `develop_id` - 新的 `develop_id`，可以是 `Some(id)` 或 `None` (表示置空)。
///
/// # Returns
///
/// 成功时返回 `Ok(())`，失败时返回错误信息字符串。
#[tauri::command]
pub fn alter_game_develop(
    app_handle: AppHandle,
    game_id: i64,
    develop_id: Option<i64>,
) -> Result<(), String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    // 如果传入的 develop_id 是 Some(id)，需要确保这个 id 在 develops_table 中存在
    if let Some(d_id) = develop_id {
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM develops_table WHERE develop_id = ?1)",
            params![d_id],
            |row| row.get(0)
        ).map_err(|e| format!("检查 develop_id {} 有效性失败: {}", d_id, e))?;

        if !exists {
            return Err(format!("开发商 ID {} 不存在于 develops_table 中", d_id));
        }
    }


    let rows_affected = conn
        .execute(
            "UPDATE galgame_info SET develop_id = ?1 WHERE id = ?2",
            params![develop_id, game_id],
        )
        .map_err(|e| format!("更新游戏 (ID: {}) 的 develop_id 失败: {}", game_id, e))?;

    if rows_affected == 0 {
        Err(format!("未找到 ID 为 {} 的游戏记录进行 develop_id 更新", game_id))
    } else {
        Ok(())
    }
}

/// 获取指定游戏的开发商名称
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 游戏的 ID。
///
/// # Returns
///
/// 成功时返回 `Ok(Some(develop_name))` 或 `Ok(None)` (如果游戏没有开发商信息或 develop_id 为 NULL)，
/// 失败时返回错误信息字符串。
#[tauri::command]
pub fn get_game_develop_name(app_handle: AppHandle, game_id: i64) -> Result<Option<String>, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let mut stmt = conn
        .prepare(
            "SELECT dt.develop_name
             FROM galgame_info gi
             LEFT JOIN develops_table dt ON gi.develop_id = dt.develop_id
             WHERE gi.id = ?1",
        )
        .map_err(|e| format!("准备查询游戏开发商名称失败: {}", e))?;

    // 使用 query_row(...).optional() 来处理可能没有结果或 develop_id 为 NULL (导致 LEFT JOIN 结果为 NULL) 的情况
    let develop_name_option: Option<String> = stmt
        .query_row(params![game_id], |row| row.get(0))
        .optional()
        .map_err(|e| format!("执行查询游戏开发商名称 (ID: {}) 失败: {}", game_id, e))?;
        
    Ok(develop_name_option)
}