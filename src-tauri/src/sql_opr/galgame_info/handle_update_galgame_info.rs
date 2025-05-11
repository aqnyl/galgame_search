
use rusqlite::{Connection, Result as SqlResult, params, ToSql, Transaction, OptionalExtension};
use serde::Deserialize;
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo};
use std::path::Path;
use serde_json::Value;
use rusqlite::types::Value as SqlValue;
use regex::Regex;
use std::fs;
use crate::sql_opr::db_info_update::check_image_exist;

// --- 数据结构定义 ---

/// 用于从前端接收 galgame_info 表数据的结构体 (插入时)
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NewGameInfo {
    #[serde(rename = "游戏名称")]
    game_name: String,
    #[serde(rename = "存储名称")]
    storage_name: String,
    #[serde(rename = "大小")]
    size: Option<i64>,
    #[serde(rename = "生肉")]
    raw: Option<i64>,
    #[serde(rename = "压缩格式")]
    compression_format: Option<String>,
    #[serde(rename = "压缩大小")]
    compressed_size: Option<i64>,
    #[serde(rename = "上传时间")]
    upload_time: Option<String>,
    #[serde(rename = "密码")]
    password: String,
    #[serde(rename = "补充说明")]
    description: Option<String>,
    image_name: Option<String>,
    image_url: Option<String>,
    img_url_preview: Option<String>,
    #[serde(default)] // 如果前端可能不发送此字段，则使用默认值 (None)
    develop_name: Option<String>, // 改为开发商名称
    tags: Option<Vec<String>>, 
}

/// 用于从前端接收 update_info 表数据的结构体 (更新时)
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

fn insert_initial_update_info(tx: &Transaction, game_id: i64) -> SqlResult<()> {
    tx.execute(
        "INSERT INTO update_info (id, \"123_status\", baidu_status) VALUES (?1, 0, 0)",
        params![game_id],
    )?;
    Ok(())
}

/// 根据开发商名称获取或创建开发商ID。
/// 如果名称为空或仅含空白，则视为“其他/未知”。
fn get_or_create_develop_id_txn(tx: &Transaction, develop_name_opt: Option<&String>) -> SqlResult<Option<i64>> {
    let name_to_process = develop_name_opt
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("其他/未知"); // 默认开发商名称

    let mut stmt_check = tx.prepare("SELECT develop_id FROM develops_table WHERE develop_name = ?1")?;
    let existing_id: Option<i64> = stmt_check.query_row(params![name_to_process], |row| row.get(0)).optional()?;

    if let Some(id) = existing_id {
        Ok(Some(id))
    } else {
        let mut stmt_insert = tx.prepare("INSERT INTO develops_table (develop_name) VALUES (?1)")?;
        stmt_insert.execute(params![name_to_process])?;
        Ok(Some(tx.last_insert_rowid()))
    }
}


fn get_or_create_tag_id_txn(tx: &Transaction, tag_name: &str) -> SqlResult<i64> {
    let trimmed_tag_name = tag_name.trim();
    if trimmed_tag_name.is_empty() {
        // 或者返回一个特定的错误类型
        return Err(rusqlite::Error::ExecuteReturnedResults); // 简单示例错误
    }
    let mut stmt_check = tx.prepare("SELECT tag_id FROM tag_table WHERE tag_name = ?1")?;
    let existing_id: Option<i64> = stmt_check.query_row(params![trimmed_tag_name], |row| row.get(0)).optional()?;

    if let Some(id) = existing_id {
        Ok(id)
    } else {
        let mut stmt_insert = tx.prepare("INSERT INTO tag_table (tag_name) VALUES (?1)")?;
        stmt_insert.execute(params![trimmed_tag_name])?;
        Ok(tx.last_insert_rowid())
    }
}

fn set_game_tags_txn(tx: &Transaction, game_id: i64, tag_names: &Vec<String>) -> SqlResult<()> {
    tx.execute("DELETE FROM game_tag_table WHERE game_id = ?1", params![game_id])?;

    if tag_names.is_empty() {
        return Ok(());
    }

    let mut stmt_link = tx.prepare("INSERT INTO game_tag_table (game_id, tag_id) VALUES (?1, ?2)")?;
    for tag_name in tag_names {
        let trimmed_name = tag_name.trim();
        if trimmed_name.is_empty() {
            continue;
        }
        match get_or_create_tag_id_txn(tx, trimmed_name) {
            Ok(tag_id) => {
                stmt_link.execute(params![game_id, tag_id])?;
            }
            Err(e) => {
                // 记录日志或处理特定错误，例如，如果 get_or_create_tag_id_txn 返回了因空标签名导致的错误
                eprintln!("Failed to get or create tag_id for '{}': {}", trimmed_name, e);
                // 根据业务逻辑决定是否要因为单个标签失败而回滚整个事务
                // return Err(e); // 如果需要，则传播错误
            }
        }
    }
    Ok(())
}


// --- Tauri 命令 ---

#[tauri::command]
pub fn insert_galgame_info(
    app_handle: AppHandle,
    game_data: NewGameInfo,
) -> Result<i64, String> {
    if game_data.game_name.trim().is_empty() {
        return Err("游戏名称不能为空".to_string());
    }
    if game_data.storage_name.trim().is_empty() {
        return Err("存储名称不能为空".to_string());
    }

    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let mut conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let tx = conn.transaction()
        .map_err(|e| format!("开启事务失败: {}", e))?;

    let new_id: i64;
    { 
        // 处理开发商名称
        let final_develop_id = get_or_create_develop_id_txn(&tx, game_data.develop_name.as_ref())
            .map_err(|e| format!("处理开发商名称失败: {}", e))?;

        let sql = "
            INSERT INTO galgame_info (
                \"游戏名称\", 存储名称, 大小, 生肉, 压缩格式, 压缩大小, 上传时间, 密码,
                补充说明, image_name, image_url, img_url_preview, develop_id 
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
                game_data.password,
                game_data.description,
                game_data.image_name,
                game_data.image_url,
                game_data.img_url_preview,
                final_develop_id, // 使用处理后的 develop_id
            ],
        ).map_err(|e| format!("插入 galgame_info 失败: {}", e))?;

        new_id = tx.last_insert_rowid();

        insert_initial_update_info(&tx, new_id)
            .map_err(|e| format!("创建初始 update_info 记录失败: {}", e))?;

        if let Some(tag_names) = &game_data.tags {
            if !tag_names.is_empty() {
                set_game_tags_txn(&tx, new_id, tag_names)
                    .map_err(|e| format!("处理游戏标签失败: {}", e))?;
            }
        }
    } 

    tx.commit()
        .map_err(|e| format!("提交事务失败: {}", e))?;

    Ok(new_id)
}


#[tauri::command]
pub fn update_galgame_info(
    app_handle: AppHandle,
    game_id: i64,
    game_data: Value, 
) -> Result<(), String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let mut conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;
    
    let tx = conn.transaction().map_err(|e| format!("开启事务失败: {}", e))?;

    { 
        let game_obj = match game_data.as_object() {
            Some(obj) => obj,
            None => { 
                return Err("传入的 game_data 不是一个有效的 JSON 对象".to_string());
            }
        };

        let mut set_clauses = Vec::new();
        let mut params_list: Vec<Box<dyn ToSql>> = Vec::new();

        let field_mappings_basic: Vec<(&str, &str, fn(&Value) -> Result<Box<dyn ToSql>, String>)> = vec![
            ("游戏名称", "\"游戏名称\"", |v| v.as_str().map(|s| Box::new(s.to_string()) as Box<dyn ToSql>).ok_or_else(|| "游戏名称必须是字符串".to_string())),
            ("存储名称", "存储名称", |v| v.as_str().map(|s| Box::new(s.to_string()) as Box<dyn ToSql>).ok_or_else(|| "存储名称必须是字符串".to_string())),
            ("大小", "大小", |v| Ok(Box::new(v.as_i64()) as Box<dyn ToSql>)),
            ("生肉", "生肉", |v| Ok(Box::new(v.as_i64()) as Box<dyn ToSql>)),
            ("压缩格式", "压缩格式", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
            ("压缩大小", "压缩大小", |v| Ok(Box::new(v.as_i64()) as Box<dyn ToSql>)),
            ("上传时间", "上传时间", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
            ("密码", "密码", |v| v.as_str().map(|s| Box::new(s.to_string()) as Box<dyn ToSql>).ok_or_else(|| "密码必须是字符串".to_string())),
            ("补充说明", "补充说明", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
            ("image_name", "image_name", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
            ("image_url", "image_url", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
            ("img_url_preview", "img_url_preview", |v| Ok(Box::new(v.as_str().map(|s| s.to_string())) as Box<dyn ToSql>)),
        ];

        for (json_key, db_col, value_processor) in field_mappings_basic {
            if let Some(value) = game_obj.get(json_key) {
                 if value.is_null() && ( 
                    db_col == "大小" || db_col == "生肉" || db_col == "压缩格式" || 
                    db_col == "压缩大小" || db_col == "上传时间" || db_col == "补充说明" || 
                    db_col == "image_name" || db_col == "image_url" || db_col == "img_url_preview"
                 ) {
                    set_clauses.push(format!("{} = ?", db_col));
                    params_list.push(Box::new(SqlValue::Null));
                } else if !value.is_null() { 
                     match value_processor(value) {
                        Ok(param_value) => {
                            set_clauses.push(format!("{} = ?", db_col));
                            params_list.push(param_value);
                        }
                        Err(e) => {
                            let _ = tx.rollback().map_err(|rb_err| eprintln!("Rollback on error failed: {}", rb_err));
                            return Err(format!("处理字段 '{}' 时出错: {}", json_key, e));
                        }
                    }
                }
            }
        }

        // 单独处理 develop_name -> develop_id
        if let Some(develop_name_value) = game_obj.get("developName") { // 前端应发送 developName
            let develop_name_opt = develop_name_value.as_str().map(|s| s.to_string());
            match get_or_create_develop_id_txn(&tx, develop_name_opt.as_ref()) {
                Ok(dev_id_opt) => {
                    set_clauses.push("develop_id = ?".to_string());
                    params_list.push(Box::new(dev_id_opt)); // Option<i64>可以直接用作参数
                }
                Err(e) => {
                    let _ = tx.rollback();
                    return Err(format!("处理开发商名称 {:?} 失败: {}", develop_name_opt, e));
                }
            }
        }


        if !set_clauses.is_empty() {
            let set_clause = set_clauses.join(", ");
            let sql = format!("UPDATE galgame_info SET {} WHERE id = ?", set_clause);
            params_list.push(Box::new(game_id));
            
            let params_ref: Vec<&dyn ToSql> = params_list.iter().map(|b| b.as_ref()).collect();
            let rows_affected = tx.execute(&sql, rusqlite::params_from_iter(params_ref))
                .map_err(|e| format!("动态更新 galgame_info (ID: {}) 失败: {}", game_id, e))?;

            if rows_affected == 0 && !set_clauses.is_empty() {
                // 只有在尝试更新但没有行受影响时才可能是错误（例如ID不存在）
                // 如果 set_clauses 为空（例如只更新标签），则不应在此处报错
                let _ = tx.rollback();
                return Err(format!("未找到 ID 为 {} 的游戏记录进行更新，或者数据未发生变化", game_id));
            }
        }

        // 处理标签更新
        if let Some(tags_value) = game_obj.get("tags") {
            if let Some(tag_names_str_array) = tags_value.as_array() {
                let mut tag_names: Vec<String> = Vec::new();
                for tag_val in tag_names_str_array {
                    if let Some(tag_str) = tag_val.as_str() {
                        tag_names.push(tag_str.to_string());
                    } else {
                        let _ = tx.rollback();
                        return Err("标签数组必须只包含字符串".to_string());
                    }
                }
                
                // 检查游戏是否存在，如果不存在且尝试更新标签，则报错
                let game_exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM galgame_info WHERE id = ?1)", params![game_id], |row| row.get(0))
                                        .unwrap_or(false);

                if !game_exists && !tag_names.is_empty() {
                     let _ = tx.rollback();
                     return Err(format!("未找到ID为 {} 的游戏记录来更新标签", game_id));
                }
                if game_exists { // 只有游戏存在时才更新标签
                    set_game_tags_txn(&tx, game_id, &tag_names)
                        .map_err(|e| {
                            format!("更新游戏标签失败: {}", e)
                        })?;
                }

            } else if !tags_value.is_null() {
                let _ = tx.rollback();
                return Err("'tags' 字段必须是一个字符串数组或 null".to_string());
            }
        }
    } 

    tx.commit()
        .map_err(|e| format!("提交事务失败: {}", e))?;

    Ok(())
}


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
        Err(format!("未找到 ID 为 {} 的更新信息记录进行更新, 或数据未变化", game_id))
    } else {
        Ok(())
    }
}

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
        tx.execute("DELETE FROM game_tag_table WHERE game_id = ?1", params![game_id])
            .map_err(|e| format!("删除 game_tag_table 关联记录 (game_id: {}) 失败: {}", game_id, e))?;

        tx.execute("DELETE FROM update_info WHERE id = ?1", params![game_id])
            .map_err(|e| format!("删除 update_info (ID: {}) 失败: {}", game_id, e))?; 
        
        let rows_affected_galgame = tx.execute("DELETE FROM galgame_info WHERE id = ?1", params![game_id])
            .map_err(|e| format!("删除 galgame_info (ID: {}) 失败: {}", game_id, e))?;

        if rows_affected_galgame == 0 {
            let _ = tx.rollback(); 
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
                }
            }
        }
    }
    Ok(())
}