use rusqlite::{Connection, Result as SqlResult, params};
use serde::Deserialize;
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo}; // 引入获取配置的方法和结构体
use std::path::Path;

// --- 数据结构定义 ---

/// 用于从前端接收 galgame_info 表数据的结构体 (插入时)
/// 注意字段名要与前端 formState 中的键名匹配
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")] // 如果前端发送的是 camelCase
pub struct NewGameInfo {
    #[serde(rename = "游戏名称")] // 明确指定 JSON 键名
    game_name: String, // 游戏名称 (必填)
    #[serde(rename = "存储名称")]
    storage_name: String, // 存储名称 (必填)
    #[serde(rename = "大小")]
    size: Option<i64>,
    #[serde(rename = "生肉")]
    raw: Option<i64>,
    #[serde(rename = "压缩格式")]
    compression_format: Option<String>, // 前端发送的是字符串 "zip", "rar" 等
    #[serde(rename = "压缩大小")]
    compressed_size: Option<i64>,
    #[serde(rename = "上传时间")]
    upload_time: Option<String>, // YYYY-MM-DD HH:mm:ss
    #[serde(rename = "密码")]
    password: String, // 密码 (必填)
    #[serde(rename = "补充说明")]
    description: Option<String>,
    #[serde(rename = "特殊标签")]
    special_tags: Option<String>,
    image_name: Option<String>,
    image_url: Option<String>,
    img_url_preview: Option<String>,
}

/// 用于从前端接收 update_info 表数据的结构体 (更新时)
/// 注意字段名要与前端 formState 中的键名匹配
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfoData {
    #[serde(rename = "123_status")]
    status_123: Option<i64>,
    #[serde(rename = "123_update_time")]
    update_time_123: Option<String>,
    #[serde(rename = "123_backup_type")]
    backup_type_123: Option<String>,
    #[serde(rename = "123_explain")]
    explain_123: Option<String>,
    baidu_status: Option<i64>,
    baidu_update_time: Option<String>,
    baidu_backup_type: Option<String>,
    baidu_explain: Option<String>,
}

// --- 内部辅助函数 ---

/// 内部函数：在 update_info 表中为新游戏创建一条记录，并将网盘状态初始化为 0
fn insert_initial_update_info(conn: &Connection, game_id: i64) -> SqlResult<()> {
    conn.execute(
        // 同时插入 id, 并将两个状态字段初始化为 0
        "INSERT INTO update_info (id, \"123_status\", baidu_status) VALUES (?1, 0, 0)",
        params![game_id],
    )?;
    Ok(())
}

// --- Tauri 命令 ---

/// 插入新的 galgame 信息到 galgame_info 表，并自动创建对应的 update_info 记录。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_data` - 从前端传递过来的游戏信息，包含必填字段。
///
/// # Returns
///
/// 成功时返回新插入记录的 ID，失败时返回错误信息字符串。
#[tauri::command]
pub fn insert_galgame_info(
    app_handle: AppHandle,
    game_data: NewGameInfo,
) -> Result<i64, String> {
    // 0. 简单验证 (虽然前端已验证，后端最好也检查一下)
    if game_data.game_name.trim().is_empty() {
        return Err("游戏名称不能为空".to_string());
    }
    if game_data.storage_name.trim().is_empty() {
        return Err("存储名称不能为空".to_string());
    }
    // 密码可以为空字符串，但字段必须存在

    // 1. 获取数据库路径
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    // 2. 连接数据库
    let mut conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    // 使用事务确保原子性
    let tx = conn.transaction()
        .map_err(|e| format!("开启事务失败: {}", e))?;

    let new_id: i64;
    // 3. 执行 galgame_info 插入
    { // 限制 tx 的生命周期
        let sql = "
            INSERT INTO galgame_info (
                \"游戏名称\", 存储名称, 大小, 生肉, 压缩格式, 压缩大小, 上传时间, 密码,
                补充说明, 特殊标签, image_name, image_url, img_url_preview
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13);
        ";
        tx.execute(
            sql,
            params![
                game_data.game_name,
                game_data.storage_name,
                game_data.size,
                game_data.raw,
                game_data.compression_format,
                game_data.compressed_size,
                game_data.upload_time,
                game_data.password, // 密码是必填的 String
                game_data.description,
                game_data.special_tags,
                game_data.image_name,
                game_data.image_url,
                game_data.img_url_preview,
            ],
        ).map_err(|e| format!("插入 galgame_info 失败: {}", e))?;

        // 4. 获取新插入的 ID
        new_id = tx.last_insert_rowid();

        // 5. 调用内部函数插入空的 update_info 记录
        insert_initial_update_info(&tx, new_id)
            .map_err(|e| format!("创建初始 update_info 记录失败: {}", e))?;
    } // tx 在这里被消耗

    // 6. 提交事务
    tx.commit()
        .map_err(|e| format!("提交事务失败: {}", e))?;

    // 7. 返回新 ID
    Ok(new_id)
}


/// 更新指定 ID 的 galgame_info 信息。
/// 注意：此函数会更新所有传入的字段，如果某个字段在 `game_data` 中为 None，
/// 数据库中对应的值可能会被设为 NULL（取决于字段定义）。
/// 如果只想更新部分字段，需要更复杂的逻辑（例如动态构建 SQL 或先查询再合并）。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 要更新的游戏记录的 ID。
/// * `game_data` - 包含要更新字段的新数据。
///
/// # Returns
///
/// 成功时返回 `Ok(())`，失败时返回错误信息字符串。
#[tauri::command]
pub fn update_galgame_info(
    app_handle: AppHandle,
    game_id: i64,
    game_data: NewGameInfo, // 复用 NewGameInfo 结构体，所有字段变为可选更新
) -> Result<(), String> {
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

    // 3. 执行更新操作
    let sql = "
        UPDATE galgame_info SET
            \"游戏名称\" = ?1, 存储名称 = ?2, 大小 = ?3, 生肉 = ?4, 压缩格式 = ?5,
            压缩大小 = ?6, 上传时间 = ?7, 密码 = ?8, 补充说明 = ?9, 特殊标签 = ?10,
            image_name = ?11, image_url = ?12, img_url_preview = ?13
        WHERE id = ?14;
    ";
    let rows_affected = conn.execute(
        sql,
        params![
            game_data.game_name, // 即使是更新，也需要提供所有字段的值
            game_data.storage_name,
            game_data.size,
            game_data.raw,
            game_data.compression_format,
            game_data.compressed_size,
            game_data.upload_time,
            game_data.password,
            game_data.description,
            game_data.special_tags,
            game_data.image_name,
            game_data.image_url,
            game_data.img_url_preview,
            game_id,
        ],
    ).map_err(|e| format!("更新 galgame_info (ID: {}) 失败: {}", game_id, e))?;

    if rows_affected == 0 {
        Err(format!("未找到 ID 为 {} 的游戏记录进行更新", game_id))
    } else {
        Ok(())
    }
}


/// 更新指定 ID 的 update_info 信息。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 要更新的游戏记录的 ID。
/// * `update_data` - 包含要更新字段的新数据。
///
/// # Returns
///
/// 成功时返回 `Ok(())`，失败时返回错误信息字符串。
#[tauri::command]
pub fn update_galgame_update_info(
    app_handle: AppHandle,
    game_id: i64,
    update_data: UpdateInfoData,
) -> Result<(), String> {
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

    // 3. 执行更新操作
    // 注意：这里的字段名要和数据库表中的列名完全一致
    let sql = "
        UPDATE update_info SET
            \"123_status\" = ?1, \"123_update_time\" = ?2, \"123_backup_type\" = ?3, \"123_explain\" = ?4,
            baidu_status = ?5, baidu_update_time = ?6, baidu_backup_type = ?7, baidu_explain = ?8
        WHERE id = ?9;
    ";
    let rows_affected = conn.execute(
        sql,
        params![
            update_data.status_123,
            update_data.update_time_123,
            update_data.backup_type_123,
            update_data.explain_123,
            update_data.baidu_status,
            update_data.baidu_update_time,
            update_data.baidu_backup_type,
            update_data.baidu_explain,
            game_id,
        ],
    ).map_err(|e| format!("更新 update_info (ID: {}) 失败: {}", game_id, e))?;

    if rows_affected == 0 {
        // 理论上 update_info 记录应该在 insert_galgame_info 时创建了
        // 如果这里找不到，可能是逻辑错误或数据不一致
        Err(format!("未找到 ID 为 {} 的更新信息记录进行更新", game_id))
    } else {
        Ok(())
    }
}
