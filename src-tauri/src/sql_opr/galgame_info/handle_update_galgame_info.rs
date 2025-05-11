
use rusqlite::{Connection, Result as SqlResult, params, ToSql, Transaction};
use serde::Deserialize;
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo}; // 引入获取配置的方法和结构体
use std::path::Path;
use serde_json::Value; // 引入 serde_json::Value
use rusqlite::types::Value as SqlValue; // 引入 rusqlite 的 Value 用于参数
use regex::Regex; // 引入 Regex
use std::fs; // 引入文件系统操作
use crate::sql_opr::db_info_update::check_image_exist; // 引入检查图片的函数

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
    compression_format: Option<String>,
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
    develop_id: Option<i64>, // 新增：开发商ID (外键)
}

/// 用于从前端接收 update_info 表数据的结构体 (更新时)
/// 注意字段名要与前端 formState 中的键名匹配
#[derive(Deserialize, Debug)]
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
fn insert_initial_update_info(conn: &Transaction, game_id: i64) -> SqlResult<()> {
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
    // 0. 简单验证
    if game_data.game_name.trim().is_empty() {
        return Err("游戏名称不能为空".to_string());
    }
    if game_data.storage_name.trim().is_empty() {
        return Err("存储名称不能为空".to_string());
    }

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
                补充说明, 特殊标签, image_name, image_url, img_url_preview, develop_id
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14);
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
                game_data.password,
                game_data.description,
                game_data.special_tags,
                game_data.image_name,
                game_data.image_url,
                game_data.img_url_preview,
                game_data.develop_id, // 新增 develop_id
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
/// 只更新 `game_data` JSON 对象中存在的字段。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `game_id` - 要更新的游戏记录的 ID。
/// * `game_data` - 一个 JSON 对象，包含要更新的字段及其新值。
///
/// # Returns
///
/// 成功时返回 `Ok(())`，失败时返回错误信息字符串。
#[tauri::command]
pub fn update_galgame_info(
    app_handle: AppHandle,
    game_id: i64,
    game_data: Value, // 接收通用的 JSON Value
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

    // 3. 解析 game_data 并构建 SQL
    let game_obj = match game_data.as_object() {
        Some(obj) => obj,
        None => return Err("传入的 game_data 不是一个有效的 JSON 对象".to_string()),
    };

    let mut set_clauses = Vec::new();
    let mut params_list: Vec<Box<dyn ToSql>> = Vec::new();

    // --- 映射前端字段名到数据库列名和处理逻辑 ---
    // (json_key, db_col, value_processor)
    let field_mappings: Vec<(&str, &str, fn(&Value) -> Result<Box<dyn ToSql>, String>)> = vec![
        ("游戏名称", "\"游戏名称\"", |v| v.as_str().map(|s| Box::new(s.to_string()) as Box<dyn ToSql>).ok_or_else(|| "游戏名称必须是字符串".to_string())),
        ("存储名称", "存储名称", |v| v.as_str().map(|s| Box::new(s.to_string()) as Box<dyn ToSql>).ok_or_else(|| "存储名称必须是字符串".to_string())),
        ("大小", "大小", |v| Ok(Box::new(v.as_i64()) as Box<dyn ToSql>)),
        ("生肉", "生肉", |v| Ok(Box::new(v.as_i64()) as Box<dyn ToSql>)),
        ("压缩格式", "压缩格式", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
        ("压缩大小", "压缩大小", |v| Ok(Box::new(v.as_i64()) as Box<dyn ToSql>)),
        ("上传时间", "上传时间", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
        ("密码", "密码", |v| v.as_str().map(|s| Box::new(s.to_string()) as Box<dyn ToSql>).ok_or_else(|| "密码必须是字符串".to_string())),
        ("补充说明", "补充说明", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
        ("特殊标签", "特殊标签", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
        ("image_name", "image_name", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
        ("image_url", "image_url", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
        ("img_url_preview", "img_url_preview", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
        ("develop_id", "develop_id", |v| Ok(Box::new(v.as_i64()) as Box<dyn ToSql>)), // 新增 develop_id
    ];

    for (json_key, db_col, value_processor) in field_mappings {
        if let Some(value) = game_obj.get(json_key) {
            if value.is_null() {
                // 对于允许 NULL 的字段
                 match db_col {
                    "大小" | "生肉" | "压缩格式" | "压缩大小" | "上传时间" |
                    "补充说明" | "特殊标签" | "image_name" | "image_url" | "img_url_preview" | "develop_id" => {
                        set_clauses.push(format!("{} = ?", db_col));
                        params_list.push(Box::new(SqlValue::Null));
                    }
                    // 不允许 NULL 的字段（如游戏名称、存储名称、密码），如果收到 null，则忽略或报错
                    // 这里选择忽略，前端应保证
                    _ => {}
                }
            } else {
                match value_processor(value) {
                    Ok(param_value) => {
                        set_clauses.push(format!("{} = ?", db_col));
                        params_list.push(param_value);
                    }
                    Err(e) => return Err(format!("处理字段 '{}' 时出错: {}", json_key, e)),
                }
            }
        }
    }

    if set_clauses.is_empty() {
        return Ok(()); // 没有提供任何要更新的字段
    }

    // 4. 构建最终 SQL
    let set_clause = set_clauses.join(", ");
    let sql = format!("UPDATE galgame_info SET {} WHERE id = ?", set_clause);

    // 5. 添加 game_id 到参数列表末尾
    params_list.push(Box::new(game_id));

    // 6. 执行更新操作
    let params_ref: Vec<&dyn ToSql> = params_list.iter().map(|b| b.as_ref()).collect();
    let rows_affected = conn.execute(&sql, rusqlite::params_from_iter(params_ref))
        .map_err(|e| format!("动态更新 galgame_info (ID: {}) 失败: {}", game_id, e))?;

    if rows_affected == 0 {
        Err(format!("未找到 ID 为 {} 的游戏记录进行更新", game_id))
    } else {
        Ok(())
    }
}


/// 更新指定 ID 的 update_info 信息。
#[tauri::command]
pub fn update_galgame_update_info(
    app_handle: AppHandle,
    game_id: i64,
    update_data: UpdateInfoData,
) -> Result<(), String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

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
        Err(format!("未找到 ID 为 {} 的更新信息记录进行更新", game_id))
    } else {
        Ok(())
    }
}

/// 获取推荐的下一个备份存储名称 (格式如: 数字-xgal)。
#[tauri::command]
pub fn get_recommend_backup_name(app_handle: AppHandle) -> Result<String, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let mut stmt = conn.prepare("SELECT 存储名称 FROM galgame_info")
        .map_err(|e| format!("准备查询存储名称失败: {}", e))?;

    let storage_names_iter = stmt.query_map([], |row| row.get::<usize, Option<String>>(0))
        .map_err(|e| format!("执行查询存储名称失败: {}", e))?;

    let re = Regex::new(r"^(\d+)-xgal$").map_err(|e| format!("创建正则表达式失败: {}", e))?;
    let mut max_num = 0;

    for name_result in storage_names_iter {
        if let Ok(Some(name)) = name_result {
            if let Some(caps) = re.captures(&name) {
                if let Some(num_str) = caps.get(1) {
                    if let Ok(num) = num_str.as_str().parse::<i64>() {
                        if num > max_num {
                            max_num = num;
                        }
                    }
                }
            }
        }
    }
    let recommend_name = format!("{}-xgal", max_num + 1);
    Ok(recommend_name)
}

/// 删除指定 ID 的游戏记录及其关联信息（包括可能的图片文件和标签关联）。
#[tauri::command]
pub fn delete_game(app_handle: AppHandle, game_id: i64) -> Result<(), String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let image_check_result = check_image_exist(app_handle.clone(), game_id)?;

    let mut conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let tx = conn.transaction().map_err(|e| format!("开启事务失败: {}", e))?;

    {
        // 1. 删除 game_tag_table 中的关联记录 (因为有外键约束)
        tx.execute("DELETE FROM game_tag_table WHERE game_id = ?1", params![game_id])
            .map_err(|e| format!("删除 game_tag_table 关联记录 (game_id: {}) 失败: {}", game_id, e))?;

        // 2. 删除 update_info 中的记录
        // 即使 update_info 可能没有对应记录，也尝试删除，忽略找不到的情况 (通常它应该存在)
        tx.execute("DELETE FROM update_info WHERE id = ?1", params![game_id])
            .map_err(|e| format!("删除 update_info (ID: {}) 失败: {}", game_id, e))?;
        
        // 3. 删除 galgame_info 中的记录
        let rows_affected_galgame = tx.execute("DELETE FROM galgame_info WHERE id = ?1", params![game_id])
            .map_err(|e| format!("删除 galgame_info (ID: {}) 失败: {}", game_id, e))?;

        if rows_affected_galgame == 0 {
            tx.rollback().map_err(|e_rb| format!("回滚事务失败: {} (原始错误: 未找到游戏记录)", e_rb))?;
            return Err(format!("未找到 ID 为 {} 的游戏记录进行删除", game_id));
        }
    }

    tx.commit().map_err(|e| format!("提交事务失败: {}", e))?;

    if image_check_result.exists {
        if let Some(full_path) = image_check_result.full_path {
            match fs::remove_file(&full_path) {
                Ok(_) => println!("成功删除图片文件: {}", full_path),
                Err(e) => {
                    eprintln!("警告：成功删除数据库记录，但删除图片 {} 失败: {}", full_path, e);
                    // 可以选择将此警告作为部分成功信息返回，或仅记录日志
                }
            }
        }
    }

    Ok(())
}