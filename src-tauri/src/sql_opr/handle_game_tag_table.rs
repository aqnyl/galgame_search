use rusqlite::{params, Connection, Result as SqlResult, Transaction, Row};
use tauri::AppHandle;
use std::path::Path;
use crate::file_opr::parse::{get_toml_info, TomlInfo}; // 引入获取配置的方法和结构体

/// 检查 tag_table 是否有这个标签名称
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `tag_name` - 要检查的标签名称。
///
/// # Returns
///
/// 成功时返回 `Ok(true)` (存在) 或 `Ok(false)` (不存在)，失败时返回错误信息字符串。
#[tauri::command]
pub fn check_tag_name_exists(app_handle: AppHandle, tag_name: String) -> Result<bool, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let mut stmt = conn
        .prepare("SELECT 1 FROM tag_table WHERE tag_name = ?1 LIMIT 1")
        .map_err(|e| format!("准备查询 tag_name 失败: {}", e))?;

    let exists = stmt
        .exists(params![tag_name])
        .map_err(|e| format!("执行查询 tag_name 失败: {}", e))?;

    Ok(exists)
}

/// 添加新的 tag 到 tag_table
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `tag_name` - 要添加的标签名称。
///
/// # Returns
///
/// 成功时返回新插入标签的 `tag_id`，失败时返回错误信息字符串 (例如标签名已存在)。
#[tauri::command]
pub fn add_tag(app_handle: AppHandle, tag_name: String) -> Result<i64, String> {
    if tag_name.trim().is_empty() {
        return Err("标签名称不能为空".to_string());
    }

    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    #[allow(unused_mut)]
    let mut conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    // UNIQUE 约束会在插入重复 tag_name 时导致错误
    match conn.execute(
        "INSERT INTO tag_table (tag_name) VALUES (?1)",
        params![tag_name],
    ) {
        Ok(_) => Ok(conn.last_insert_rowid()),
        Err(e) => {
            if e.to_string().contains("UNIQUE constraint failed: tag_table.tag_name") {
                Err(format!("添加标签失败: 标签名称 '{}' 已存在", tag_name))
            } else {
                Err(format!("添加标签 '{}' 失败: {}", tag_name, e))
            }
        }
    }
}

/// 获取给定游戏的所有 tag_id 列表
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 游戏的 ID。
///
/// # Returns
///
/// 成功时返回包含所有 `tag_id` 的 `Vec<i64>`，失败时返回错误信息字符串。
#[tauri::command]
pub fn get_game_tag_ids(app_handle: AppHandle, game_id: i64) -> Result<Vec<i64>, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let mut stmt = conn
        .prepare("SELECT tag_id FROM game_tag_table WHERE game_id = ?1")
        .map_err(|e| format!("准备查询 game_tag_table 失败: {}", e))?;

    let ids_iter = stmt
        .query_map(params![game_id], |row| row.get(0))
        .map_err(|e| format!("执行查询 game_tag_table 失败: {}", e))?;

    let mut tag_ids = Vec::new();
    for id_result in ids_iter {
        match id_result {
            Ok(id) => tag_ids.push(id),
            Err(e) => return Err(format!("读取 tag_id 失败: {}", e)),
        }
    }
    Ok(tag_ids)
}

/// 修改游戏的标签关联 (重写)
/// 给定数组为 tag_id，删除之前游戏相关 tag_id，添加这些 id。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 要修改标签的游戏的 ID。
/// * `tag_ids` - 新的 `tag_id` 列表。
///
/// # Returns
///
/// 成功时返回 `Ok(())`，失败时返回错误信息字符串。
#[tauri::command]
pub fn alter_game_tag(
    app_handle: AppHandle,
    game_id: i64,
    tag_ids: Vec<i64>,
) -> Result<(), String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let mut conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let tx = conn
        .transaction()
        .map_err(|e| format!("开启事务失败: {}", e))?;

    // 1. 删除旧的关联
    tx.execute("DELETE FROM game_tag_table WHERE game_id = ?1", params![game_id])
        .map_err(|e| format!("删除旧的游戏标签关联 (game_id: {}) 失败: {}", game_id, e))?;

    // 2. 添加新的关联
    // 检查 tag_id 是否在 tag_table 中存在 (可选，但推荐以保持数据完整性)
    // 这里为了简化，假设传入的 tag_ids 都是有效的。如果需要，可以先查询 tag_table。
    for tag_id in tag_ids {
        // 检查 tag_id 是否有效
        let tag_exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM tag_table WHERE tag_id = ?1)",
            params![tag_id],
            |row| row.get(0),
        ).map_err(|e| format!("检查 tag_id {} 有效性失败: {}", tag_id, e))?;

        if !tag_exists {
            tx.rollback().map_err(|rb_err| format!("回滚事务失败 (tag_id {} 不存在): {}", tag_id, rb_err))?;
            return Err(format!("标签 ID {} 不存在于 tag_table 中", tag_id));
        }

        match tx.execute(
            "INSERT INTO game_tag_table (game_id, tag_id) VALUES (?1, ?2)",
            params![game_id, tag_id],
        ) {
            Ok(_) => {}
            Err(e) => {
                // 如果发生 UNIQUE constraint failed，可能是因为 tag_ids 向量中包含重复项，或者前端逻辑问题
                // 或者是 game_id 和一个已经存在的 tag_id 再次插入 (理论上 delete 后不应发生)
                 tx.rollback().map_err(|rb_err| format!("回滚事务失败: {} (原始错误: {})", rb_err, e))?;
                return Err(format!(
                    "添加新的游戏标签关联 (game_id: {}, tag_id: {}) 失败: {}",
                    game_id, tag_id, e
                ));
            }
        }
    }

    tx.commit()
        .map_err(|e| format!("提交事务失败: {}", e))?;

    Ok(())
}


/// 获取给定游戏的所有标签名称列表
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 游戏的 ID。
///
/// # Returns
///
/// 成功时返回包含所有 `tag_name` 的 `Vec<String>`，失败时返回错误信息字符串。
#[tauri::command]
pub fn get_game_tag_names(app_handle: AppHandle, game_id: i64) -> Result<Vec<String>, String> {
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
            "SELECT t.tag_name
             FROM tag_table t
             JOIN game_tag_table gtt ON t.tag_id = gtt.tag_id
             WHERE gtt.game_id = ?1",
        )
        .map_err(|e| format!("准备查询游戏标签名称失败: {}", e))?;

    let names_iter = stmt
        .query_map(params![game_id], |row| row.get(0))
        .map_err(|e| format!("执行查询游戏标签名称失败: {}", e))?;

    let mut tag_names = Vec::new();
    for name_result in names_iter {
        match name_result {
            Ok(name) => tag_names.push(name),
            Err(e) => return Err(format!("读取 tag_name 失败: {}", e)),
        }
    }
    Ok(tag_names)
}

/// 获取所有标签名称列表
///
/// # Returns
///
/// 成功时返回包含所有 `tag_name` 的 `Vec<String>`，失败时返回错误信息字符串。
#[tauri::command]
pub fn get_all_tag_names(app_handle: AppHandle) -> Result<Vec<String>, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let mut stmt = conn
        .prepare("SELECT tag_name FROM tag_table")
        .map_err(|e| format!("准备查询所有标签名称失败: {}", e))?;

    let names_iter = stmt
        .query_map(params![], |row| row.get(0))
        .map_err(|e| format!("执行查询所有标签名称失败: {}", e))?;

    let mut tag_names = Vec::new();
    for name_result in names_iter {
        match name_result {
            Ok(name) => tag_names.push(name),
            Err(e) => return Err(format!("读取 tag_name 失败: {}", e)),
        }
    }
    Ok(tag_names)
}