use rusqlite::{Connection, Result as SqlResult, params, Error as RusqliteError, OptionalExtension, ToSql};
use serde::{Serialize, Deserialize};
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo};
use std::path::Path;

/// 代表数据库中一条 galgame 信息的结构体 (用于列表显示)
#[derive(Serialize, Debug, Clone)]
pub struct GameInfo {
    id: i64,
    size: Option<i64>,
    raw: Option<i64>,
    compression_format: Option<String>,
    compressed_size: Option<i64>,
    upload_time: Option<String>,
    password: Option<String>,
    storage_name: Option<String>,
    description: Option<String>,
    special_tags: Option<String>,
    image_name: Option<String>,
    full_image_path: Option<String>,
    image_url: Option<String>,
    img_url_preview: Option<String>,
    game_name: Option<String>,
    develop_id: Option<i64>,       // 新增：开发商ID
    develop_name: Option<String>, // 新增：开发商名称
}

/// 代表从 update_info 表获取的备份信息结构体 (临时内部使用)
#[derive(Debug, Default)]
struct BackupInfo {
    status_123: Option<i64>,
    update_time_123: Option<String>,
    backup_type_123: Option<String>,
    explain_123: Option<String>,
    status_baidu: Option<i64>,
    update_time_baidu: Option<String>,
    backup_type_baidu: Option<String>,
    explain_baidu: Option<String>,
}

/// 合并后的游戏详细信息结构体，用于返回给前端
#[derive(Serialize, Debug)]
pub struct GameDetails {
    // --- 从 GameInfo 继承 ---
    id: i64,
    size: Option<i64>,
    raw: Option<i64>,
    compression_format: Option<String>,
    compressed_size: Option<i64>,
    upload_time: Option<String>,
    password: Option<String>,
    storage_name: Option<String>,
    description: Option<String>,
    special_tags: Option<String>,
    image_name: Option<String>,
    full_image_path: Option<String>,
    image_url: Option<String>,
    img_url_preview: Option<String>,
    game_name: Option<String>,
    develop_id: Option<i64>,       // 新增
    develop_name: Option<String>, // 新增
    // --- 从 BackupInfo (update_info 表) 添加 ---
    status_123: Option<i64>,
    update_time_123: Option<String>,
    backup_type_123: Option<String>,
    explain_123: Option<String>,
    status_baidu: Option<i64>,
    update_time_baidu: Option<String>,
    backup_type_baidu: Option<String>,
    explain_baidu: Option<String>,
}

/// 分页查询结果的结构体
#[derive(Serialize, Debug)]
pub struct PaginatedGamesResponse {
    games: Vec<GameInfo>,
    total_pages: i32,
    current_page: i32,
    page_size: i32,
    total_items: i64,
}

/// 用于接收前端高级搜索条件的结构体
#[derive(Deserialize, Debug, Default)]
pub struct AdvancedSearchFilters {
    keyword: Option<String>,
    search_field: Option<String>, // "game_name", "storage_name", "both"
    status_123: Option<i64>,
    status_baidu: Option<i64>,
    size_min_bytes: Option<i64>,
    size_max_bytes: Option<i64>,
    update_time_start: Option<String>, // "YYYY-MM-DD HH:MM:SS"
    update_time_end: Option<String>,   // "YYYY-MM-DD HH:MM:SS"
    // 可以考虑未来加入 develop_id 或 develop_name 作为搜索条件
}

fn row_to_game_info(row: &rusqlite::Row, base_image_path: &Option<String>) -> SqlResult<GameInfo> {
    let image_name: Option<String> = row.get(10)?; // g.image_name
    let full_image_path = match (base_image_path, &image_name) {
        (Some(base), Some(name)) if !name.is_empty() => {
            Some(Path::new(base).join(name).to_string_lossy().into_owned())
        },
        _ => None,
    };
    Ok(GameInfo {
        id: row.get(0)?,                // g.id
        size: row.get(1)?,              // g.大小
        raw: row.get(2)?,               // g.生肉
        compression_format: row.get(3)?,// g.压缩格式
        compressed_size: row.get(4)?,   // g.压缩大小
        upload_time: row.get(5)?,       // g.上传时间
        password: row.get(6)?,          // g.密码
        storage_name: row.get(7)?,      // g.存储名称
        description: row.get(8)?,       // g.补充说明
        special_tags: row.get(9)?,      // g.特殊标签
        image_name,                     // g.image_name (从上面获取)
        full_image_path,                // (拼接得到)
        image_url: row.get(11)?,        // g.image_url
        img_url_preview: row.get(12)?,  // g.img_url_preview
        game_name: row.get(13)?,        // g."游戏名称"
        develop_id: row.get(14)?,       // g.develop_id
        develop_name: row.get(15)?,     // d.develop_name
    })
}


/// 从数据库获取分页后的游戏信息。
#[tauri::command]
pub fn get_paginated_games(
    app_handle: AppHandle,
    page_num: i32,
    page_size: i32,
) -> Result<PaginatedGamesResponse, String> {
    if page_num < 1 || page_size < 1 {
        return Err("页码和每页大小必须是正数。".to_string());
    }

    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let base_image_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info LIMIT 1",
        [],
        |row| row.get(0)
    ).optional().map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    let total_items: i64 = conn.query_row("SELECT COUNT(*) FROM galgame_info", [], |row| row.get(0))
        .map_err(|e| format!("查询总记录数失败: {}", e))?;

    let total_pages = if total_items == 0 { 1 } else { ((total_items as f64 / page_size as f64).ceil()) as i32 };
    let offset = (page_num - 1) * page_size;

    let query = "
        SELECT g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称, 
               g.补充说明, g.特殊标签, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
               g.develop_id, d.develop_name
        FROM galgame_info g
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id
        ORDER BY g.id ASC
        LIMIT ?1 OFFSET ?2;
    ";
    let mut stmt = conn.prepare(query)
        .map_err(|e| format!("准备分页查询语句失败: {}", e))?;

    let game_iter = stmt.query_map(params![page_size, offset], |row| {
        row_to_game_info(row, &base_image_path)
    }).map_err(|e| format!("执行分页查询失败: {}", e))?;

    let games: Vec<GameInfo> = game_iter.collect::<SqlResult<Vec<GameInfo>>>()
        .map_err(|e| format!("处理查询结果失败: {}", e))?;

    Ok(PaginatedGamesResponse {
        games,
        total_pages,
        current_page: page_num,
        page_size,
        total_items,
    })
}

/// 根据游戏名称（模糊搜索）从数据库获取分页后的游戏信息。
#[tauri::command]
pub fn get_paginated_games_names(
    app_handle: AppHandle,
    search_term: String,
    page_num: i32,
    page_size: i32,
) -> Result<PaginatedGamesResponse, String> {
    if page_num < 1 || page_size < 1 {
        return Err("页码和每页大小必须是正数。".to_string());
    }
    if search_term.trim().is_empty() {
        return get_paginated_games(app_handle, page_num, page_size);
    }

    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let base_image_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info LIMIT 1",
        [],
        |row| row.get(0)
    ).optional().map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    let search_pattern = format!("%{}%", search_term);

    let count_query = "
        SELECT COUNT(g.id) 
        FROM galgame_info g
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id 
        WHERE g.\"游戏名称\" LIKE ?1 OR g.存储名称 LIKE ?1"; // 简单搜索游戏名或存储名

    let total_items: i64 = conn.query_row(count_query, params![&search_pattern], |row| row.get(0))
        .map_err(|e| format!("查询搜索结果总记录数失败: {}", e))?;

    let total_pages = if total_items == 0 { 1 } else { ((total_items as f64 / page_size as f64).ceil()) as i32 };
    let offset = (page_num - 1) * page_size;

    let query = "
        SELECT g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称, 
               g.补充说明, g.特殊标签, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
               g.develop_id, d.develop_name
        FROM galgame_info g
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id
        WHERE g.\"游戏名称\" LIKE ?1 OR g.存储名称 LIKE ?1 
        ORDER BY g.id ASC
        LIMIT ?2 OFFSET ?3;
    ";
    let mut stmt = conn.prepare(query)
        .map_err(|e| format!("准备搜索分页查询语句失败: {}", e))?;

    let game_iter = stmt.query_map(params![&search_pattern, page_size, offset], |row| {
        row_to_game_info(row, &base_image_path)
    }).map_err(|e| format!("执行搜索分页查询失败: {}", e))?;

    let games = game_iter.collect::<Result<Vec<GameInfo>, RusqliteError>>()
        .map_err(|e| format!("处理搜索查询结果失败: {}", e))?;

    Ok(PaginatedGamesResponse {
        games,
        total_pages,
        current_page: page_num,
        page_size,
        total_items,
    })
}

/// 根据 ID 获取游戏详情
#[tauri::command]
pub fn get_game_details_by_id(app_handle: AppHandle, id: i64) -> Result<Option<GameDetails>, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);
    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let base_image_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info LIMIT 1",
        [],
        |row| row.get(0)
    ).optional().map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    let game_info_query = "
        SELECT g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称, 
               g.补充说明, g.特殊标签, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
               g.develop_id, d.develop_name
        FROM galgame_info g
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id
        WHERE g.id = ?1;
    ";
    let game_info_result = conn.query_row(game_info_query, params![id], |row| {
        row_to_game_info(row, &base_image_path) // 使用辅助函数
    }).optional();

    let game_info = match game_info_result {
        Ok(Some(info)) => info,
        Ok(None) => return Ok(None),
        Err(e) => return Err(format!("查询 galgame_info 失败 (ID: {}): {}", id, e)),
    };

    let backup_info_query = r#"
        SELECT "123_status", "123_update_time", "123_backup_type", "123_explain", 
               baidu_status, baidu_update_time, baidu_backup_type, baidu_explain
        FROM update_info
        WHERE id = ?1;
    "#;
    let backup_info_result = conn.query_row(backup_info_query, params![id], |row| {
        Ok(BackupInfo {
            status_123: row.get(0)?,
            update_time_123: row.get(1)?,
            backup_type_123: row.get(2)?,
            explain_123: row.get(3)?,
            status_baidu: row.get(4)?,
            update_time_baidu: row.get(5)?,
            backup_type_baidu: row.get(6)?,
            explain_baidu: row.get(7)?,
        })
    }).optional();

    let backup_info = match backup_info_result {
        Ok(Some(info)) => info,
        Ok(None) => BackupInfo::default(),
        Err(e) => {
            eprintln!("查询 update_info 失败 (ID: {}): {}", id, e);
            BackupInfo::default()
        }
    };

    let details = GameDetails {
        id: game_info.id,
        size: game_info.size,
        raw: game_info.raw,
        compression_format: game_info.compression_format,
        compressed_size: game_info.compressed_size,
        upload_time: game_info.upload_time,
        password: game_info.password,
        storage_name: game_info.storage_name,
        description: game_info.description,
        special_tags: game_info.special_tags,
        image_name: game_info.image_name,
        full_image_path: game_info.full_image_path,
        image_url: game_info.image_url,
        img_url_preview: game_info.img_url_preview,
        game_name: game_info.game_name,
        develop_id: game_info.develop_id,         // 新增
        develop_name: game_info.develop_name,     // 新增
        status_123: backup_info.status_123,
        update_time_123: backup_info.update_time_123,
        backup_type_123: backup_info.backup_type_123,
        explain_123: backup_info.explain_123,
        status_baidu: backup_info.status_baidu,
        update_time_baidu: backup_info.update_time_baidu,
        backup_type_baidu: backup_info.backup_type_baidu,
        explain_baidu: backup_info.explain_baidu,
    };

    Ok(Some(details))
}

/// 高级搜索命令
#[tauri::command]
pub fn advanced_search_games(
    app_handle: AppHandle,
    filters: AdvancedSearchFilters,
    page_num: i32,
    page_size: i32,
) -> Result<PaginatedGamesResponse, String> {
    if page_num < 1 || page_size < 1 {
        return Err("页码和每页大小必须是正数。".to_string());
    }

    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);

    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let base_image_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info LIMIT 1",
        [],
        |row| row.get(0)
    ).optional().map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    let mut where_clauses: Vec<String> = Vec::new();
    let mut query_params: Vec<Box<dyn ToSql>> = Vec::new();

    // 关键字搜索 (galgame_info - g)
    if let Some(keyword) = &filters.keyword {
        if !keyword.is_empty() {
            let pattern = format!("%{}%", keyword);
            match filters.search_field.as_deref() {
                Some("game_name") => {
                    where_clauses.push(format!("g.\"游戏名称\" LIKE ?{}", query_params.len() + 1));
                    query_params.push(Box::new(pattern));
                }
                Some("storage_name") => {
                    where_clauses.push(format!("g.存储名称 LIKE ?{}", query_params.len() + 1));
                    query_params.push(Box::new(pattern));
                }
                _ => { // "both" or invalid/None
                    where_clauses.push(format!("(g.\"游戏名称\" LIKE ?{} OR g.存储名称 LIKE ?{})", query_params.len() + 1, query_params.len() + 2));
                    query_params.push(Box::new(pattern.clone()));
                    query_params.push(Box::new(pattern));
                }
            }
        }
    }

    // 状态搜索 (update_info - u)
    if filters.status_123.is_some() || filters.status_baidu.is_some() ||
       filters.update_time_start.is_some() || filters.update_time_end.is_some() {
        // 如果有任何 update_info 相关的筛选，确保连接 u 表
    }

    if let Some(status) = filters.status_123 {
        where_clauses.push(format!("u.\"123_status\" = ?{}", query_params.len() + 1));
        query_params.push(Box::new(status));
    }
    if let Some(status) = filters.status_baidu {
        where_clauses.push(format!("u.baidu_status = ?{}", query_params.len() + 1));
        query_params.push(Box::new(status));
    }
    
    // 游戏大小 (galgame_info - g)
    if let Some(min_size) = filters.size_min_bytes {
        where_clauses.push(format!("g.大小 >= ?{}", query_params.len() + 1));
        query_params.push(Box::new(min_size));
    }
    if let Some(max_size) = filters.size_max_bytes {
        where_clauses.push(format!("g.大小 <= ?{}", query_params.len() + 1));
        query_params.push(Box::new(max_size));
    }

    // 备份更新时间 (update_info - u)
    let mut time_conditions: Vec<String> = Vec::new();
    if let Some(start_time) = &filters.update_time_start {
        let param_idx = query_params.len() + 1;
        time_conditions.push(format!("(u.\"123_update_time\" >= ?{0} OR u.baidu_update_time >= ?{0})", param_idx));
        query_params.push(Box::new(start_time.clone()));
    }
    if let Some(end_time) = &filters.update_time_end {
        let param_idx = query_params.len() + 1;
        time_conditions.push(format!("(u.\"123_update_time\" <= ?{0} OR u.baidu_update_time <= ?{0})", param_idx));
        query_params.push(Box::new(end_time.clone()));
    }
    if !time_conditions.is_empty() {
        where_clauses.push(format!("({})", time_conditions.join(" AND ")));
    }
    
    let where_sql = if where_clauses.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", where_clauses.join(" AND "))
    };

    let count_query_str = format!(
        "SELECT COUNT(DISTINCT g.id) \
         FROM galgame_info g \
         LEFT JOIN update_info u ON g.id = u.id \
         LEFT JOIN develops_table d ON g.develop_id = d.develop_id \
         {}", where_sql
    );

    let params_ref_count: Vec<&dyn ToSql> = query_params.iter().map(|p| p.as_ref()).collect();
    let total_items: i64 = conn.query_row(&count_query_str, &params_ref_count[..], |row| row.get(0))
        .map_err(|e| format!("查询高级搜索结果总记录数失败 ({}): {}", count_query_str, e))?;

    let total_pages = if total_items == 0 { 1 } else { ((total_items as f64 / page_size as f64).ceil()) as i32 };
    let offset = (page_num - 1) * page_size;

    let select_query_str = format!(
       "SELECT DISTINCT g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称, \
        g.补充说明, g.特殊标签, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\", \
        g.develop_id, d.develop_name \
        FROM galgame_info g \
        LEFT JOIN update_info u ON g.id = u.id \
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id \
        {} \
        ORDER BY g.id ASC \
        LIMIT ?{} OFFSET ?{}",
        where_sql,
        query_params.len() + 1, // Index for LIMIT
        query_params.len() + 2  // Index for OFFSET
    );
    
    let mut final_params_select = query_params; // query_params is moved here
    final_params_select.push(Box::new(page_size));
    final_params_select.push(Box::new(offset));
    
    let params_ref_select: Vec<&dyn ToSql> = final_params_select.iter().map(|p| p.as_ref()).collect();

    let mut stmt = conn.prepare(&select_query_str)
        .map_err(|e| format!("准备高级搜索分页查询语句失败 ({}): {}", select_query_str, e))?;

    let game_iter = stmt.query_map(&params_ref_select[..], |row| {
        row_to_game_info(row, &base_image_path)
    }).map_err(|e| format!("执行高级搜索分页查询失败: {}", e))?;

    let games: Vec<GameInfo> = game_iter.collect::<SqlResult<Vec<GameInfo>>>()
        .map_err(|e| format!("处理高级搜索查询结果失败: {}", e))?;

    Ok(PaginatedGamesResponse {
        games,
        total_pages,
        current_page: page_num,
        page_size,
        total_items,
    })
}






