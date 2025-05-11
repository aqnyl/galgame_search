use rusqlite::{Connection, Result as SqlResult, params, Error as RusqliteError, OptionalExtension, ToSql};
use serde::{Serialize, Deserialize};
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo};
use std::path::Path;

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
    image_name: Option<String>,
    full_image_path: Option<String>,
    image_url: Option<String>,
    img_url_preview: Option<String>,
    game_name: Option<String>,
    develop_id: Option<i64>,
    develop_name: Option<String>,
    tags: Option<Vec<String>>, // 确保此字段存在
}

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

#[derive(Serialize, Debug)]
pub struct GameDetails {
    id: i64,
    size: Option<i64>,
    raw: Option<i64>,
    compression_format: Option<String>,
    compressed_size: Option<i64>,
    upload_time: Option<String>,
    password: Option<String>,
    storage_name: Option<String>,
    description: Option<String>,
    image_name: Option<String>,
    full_image_path: Option<String>,
    image_url: Option<String>,
    img_url_preview: Option<String>,
    game_name: Option<String>,
    develop_id: Option<i64>,
    develop_name: Option<String>,
    tags: Option<Vec<String>>, // 确保此字段存在
    status_123: Option<i64>,
    update_time_123: Option<String>,
    backup_type_123: Option<String>,
    explain_123: Option<String>,
    status_baidu: Option<i64>,
    update_time_baidu: Option<String>,
    backup_type_baidu: Option<String>,
    explain_baidu: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct PaginatedGamesResponse {
    games: Vec<GameInfo>,
    total_pages: i32,
    current_page: i32,
    page_size: i32,
    total_items: i64,
}

#[derive(Deserialize, Debug, Default)]
pub struct AdvancedSearchFilters {
    keyword: Option<String>,
    search_field: Option<String>,
    status_123: Option<i64>,
    status_baidu: Option<i64>,
    size_min_bytes: Option<i64>,
    size_max_bytes: Option<i64>,
    update_time_start: Option<String>,
    update_time_end: Option<String>,
    develop_name: Option<String>,
    tags: Option<Vec<String>>,
}

fn parse_tags_string(tags_str_opt: Option<String>) -> Option<Vec<String>> {
    tags_str_opt.map(|tags_str| {
        if tags_str.is_empty() {
            Vec::new()
        } else {
            tags_str.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        }
    }).filter(|v| !v.is_empty())
}

fn row_to_game_info(row: &rusqlite::Row, base_image_path: &Option<String>) -> SqlResult<GameInfo> {
    // 确保列的顺序和数量与SQL查询中的SELECT列表一致
    // g.id (0), g.大小 (1), g.生肉 (2), g.压缩格式 (3), g.压缩大小 (4), 
    // g.上传时间 (5), g.密码 (6), g.存储名称 (7), g.补充说明 (8), 
    // g.image_name (9), g.image_url (10), g.img_url_preview (11), g."游戏名称" (12),
    // g.develop_id (13), d.develop_name (14), game_tags (15)
    let image_name_val: Option<String> = row.get(9)?;
    let full_image_path = match (base_image_path, &image_name_val) {
        (Some(base), Some(name)) if !name.is_empty() => {
            Some(Path::new(base).join(name).to_string_lossy().into_owned())
        },
        _ => None,
    };
    let game_tags_str: Option<String> = row.get(15)?; // game_tags (GROUP_CONCAT的结果)

    Ok(GameInfo {
        id: row.get(0)?,
        size: row.get(1)?,
        raw: row.get(2)?,
        compression_format: row.get(3)?,
        compressed_size: row.get(4)?,
        upload_time: row.get(5)?,
        password: row.get(6)?,
        storage_name: row.get(7)?,
        description: row.get(8)?,
        image_name: image_name_val,
        full_image_path,
        image_url: row.get(10)?,
        img_url_preview: row.get(11)?,
        game_name: row.get(12)?,
        develop_id: row.get(13)?,
        develop_name: row.get(14)?,
        tags: parse_tags_string(game_tags_str),
    })
}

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
    if !db_path.exists() { return Err(format!("数据库文件不存在: {}", db_path_str)); }

    let conn = Connection::open(db_path).map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;
    let base_image_path: Option<String> = conn.query_row("SELECT image_path FROM basic_info LIMIT 1", [], |row| row.get(0)).optional().map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    let total_items: i64 = conn.query_row("SELECT COUNT(DISTINCT g.id) FROM galgame_info g", [], |row| row.get(0)).map_err(|e| format!("查询总记录数失败: {}", e))?;
    let total_pages = if total_items == 0 { 1 } else { ((total_items as f64 / page_size as f64).ceil()) as i32 };
    let offset = (page_num - 1) * page_size;

    let query = "
        SELECT
            g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称,
            g.补充说明, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
            g.develop_id, d.develop_name,
            GROUP_CONCAT(DISTINCT tt.tag_name) AS game_tags
        FROM galgame_info g
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id
        LEFT JOIN game_tag_table gtt ON g.id = gtt.game_id
        LEFT JOIN tag_table tt ON gtt.tag_id = tt.tag_id
        GROUP BY g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称,
                 g.补充说明, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
                 g.develop_id, d.develop_name 
        ORDER BY g.id ASC
        LIMIT ?1 OFFSET ?2;
    ";
    let mut stmt = conn.prepare(query).map_err(|e| format!("准备分页查询语句失败: {}", e))?;
    let game_iter = stmt.query_map(params![page_size, offset], |row| row_to_game_info(row, &base_image_path)).map_err(|e| format!("执行分页查询失败: {}", e))?;
    let games: Vec<GameInfo> = game_iter.collect::<SqlResult<Vec<GameInfo>>>().map_err(|e| format!("处理查询结果失败: {}", e))?;

    Ok(PaginatedGamesResponse { games, total_pages, current_page: page_num, page_size, total_items })
}

#[tauri::command]
pub fn get_paginated_games_names(
    app_handle: AppHandle,
    search_term: String,
    page_num: i32,
    page_size: i32,
) -> Result<PaginatedGamesResponse, String> {
    if page_num < 1 || page_size < 1 { return Err("页码和每页大小必须是正数。".to_string()); }
    if search_term.trim().is_empty() { return get_paginated_games(app_handle, page_num, page_size); }

    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);
    if !db_path.exists() { return Err(format!("数据库文件不存在: {}", db_path_str)); }

    let conn = Connection::open(db_path).map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;
    let base_image_path: Option<String> = conn.query_row("SELECT image_path FROM basic_info LIMIT 1", [], |row| row.get(0)).optional().map_err(|e| format!("查询基础图片路径失败: {}", e))?;
    let search_pattern = format!("%{}%", search_term.trim());

    // Count query needs to reflect the main query's WHERE condition
    let count_query = "
        SELECT COUNT(DISTINCT g.id)
        FROM galgame_info g
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id
        WHERE (g.\"游戏名称\" LIKE ?1 OR g.存储名称 LIKE ?1);
    ";
    let total_items: i64 = conn.query_row(count_query, params![&search_pattern], |row| row.get(0)).map_err(|e| format!("查询搜索结果总记录数失败: {}", e))?;
    let total_pages = if total_items == 0 { 1 } else { ((total_items as f64 / page_size as f64).ceil()) as i32 };
    let offset = (page_num - 1) * page_size;

    let query = "
        SELECT
            g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称,
            g.补充说明, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
            g.develop_id, d.develop_name,
            GROUP_CONCAT(DISTINCT tt.tag_name) AS game_tags
        FROM galgame_info g
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id
        LEFT JOIN game_tag_table gtt ON g.id = gtt.game_id
        LEFT JOIN tag_table tt ON gtt.tag_id = tt.tag_id
        WHERE (g.\"游戏名称\" LIKE ?1 OR g.存储名称 LIKE ?1)
        GROUP BY g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称,
                 g.补充说明, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
                 g.develop_id, d.develop_name
        ORDER BY g.id ASC
        LIMIT ?2 OFFSET ?3;
    ";
    let mut stmt = conn.prepare(query).map_err(|e| format!("准备搜索分页查询语句失败: {}", e))?;
    let game_iter = stmt.query_map(params![&search_pattern, page_size, offset], |row| row_to_game_info(row, &base_image_path)).map_err(|e| format!("执行搜索分页查询失败: {}", e))?;
    let games = game_iter.collect::<Result<Vec<GameInfo>, RusqliteError>>().map_err(|e| format!("处理搜索查询结果失败: {}", e))?;

    Ok(PaginatedGamesResponse { games, total_pages, current_page: page_num, page_size, total_items })
}

#[tauri::command]
pub fn get_game_details_by_id(app_handle: AppHandle, id: i64) -> Result<Option<GameDetails>, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);
    if !db_path.exists() { return Err(format!("数据库文件不存在: {}", db_path_str)); }

    let conn = Connection::open(db_path).map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;
    let base_image_path: Option<String> = conn.query_row("SELECT image_path FROM basic_info LIMIT 1", [], |row| row.get(0)).optional().map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    let game_info_query = "
        SELECT
            g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称,
            g.补充说明, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
            g.develop_id, d.develop_name,
            GROUP_CONCAT(DISTINCT tt.tag_name) AS game_tags
        FROM galgame_info g
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id
        LEFT JOIN game_tag_table gtt ON g.id = gtt.game_id
        LEFT JOIN tag_table tt ON gtt.tag_id = tt.tag_id
        WHERE g.id = ?1
        GROUP BY g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称,
                 g.补充说明, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\",
                 g.develop_id, d.develop_name;
    ";
    let game_info_data_result = conn.query_row(game_info_query, params![id], |row| {
        row_to_game_info(row, &base_image_path) // This already returns GameInfo
    }).optional();

    let game_info_data = match game_info_data_result {
        Ok(Some(info)) => info,
        Ok(None) => return Ok(None),
        Err(e) => return Err(format!("查询 galgame_info 失败 (ID: {}): {}", id, e)),
    };

    let backup_info_query = r#"SELECT "123_status", "123_update_time", "123_backup_type", "123_explain", baidu_status, baidu_update_time, baidu_backup_type, baidu_explain FROM update_info WHERE id = ?1;"#;
    let backup_info_result = conn.query_row(backup_info_query, params![id], |row| {
        Ok(BackupInfo {
            status_123: row.get(0)?, update_time_123: row.get(1)?, backup_type_123: row.get(2)?, explain_123: row.get(3)?,
            status_baidu: row.get(4)?, update_time_baidu: row.get(5)?, backup_type_baidu: row.get(6)?, explain_baidu: row.get(7)?,
        })
    }).optional();
    let backup_info = backup_info_result.unwrap_or_else(|e| {
        eprintln!("查询 update_info 失败 (ID: {}): {}. 使用默认值。", id, e);
        Some(BackupInfo::default())
    }).unwrap_or_default();

    let details = GameDetails {
        id: game_info_data.id, size: game_info_data.size, raw: game_info_data.raw,
        compression_format: game_info_data.compression_format, compressed_size: game_info_data.compressed_size,
        upload_time: game_info_data.upload_time, password: game_info_data.password,
        storage_name: game_info_data.storage_name, description: game_info_data.description,
        image_name: game_info_data.image_name, full_image_path: game_info_data.full_image_path,
        image_url: game_info_data.image_url, img_url_preview: game_info_data.img_url_preview,
        game_name: game_info_data.game_name, develop_id: game_info_data.develop_id,
        develop_name: game_info_data.develop_name, tags: game_info_data.tags, // <-- Use tags from GameInfo
        status_123: backup_info.status_123, update_time_123: backup_info.update_time_123,
        backup_type_123: backup_info.backup_type_123, explain_123: backup_info.explain_123,
        status_baidu: backup_info.status_baidu, update_time_baidu: backup_info.update_time_baidu,
        backup_type_baidu: backup_info.backup_type_baidu, explain_baidu: backup_info.explain_baidu,
    };
    Ok(Some(details))
}

#[tauri::command]
pub fn advanced_search_games(
    app_handle: AppHandle,
    filters: AdvancedSearchFilters,
    page_num: i32,
    page_size: i32,
) -> Result<PaginatedGamesResponse, String> {
    if page_num < 1 || page_size < 1 { return Err("页码和每页大小必须是正数。".to_string()); }
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);
    if !db_path.exists() { return Err(format!("数据库文件不存在: {}", db_path_str)); }

    let conn = Connection::open(db_path).map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;
    let base_image_path: Option<String> = conn.query_row("SELECT image_path FROM basic_info LIMIT 1", [], |row| row.get(0)).optional().map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    let mut where_clauses: Vec<String> = Vec::new();
    let mut query_params_dyn: Vec<Box<dyn ToSql>> = Vec::new();

    // Keyword search (g."游戏名称", g.存储名称)
    if let Some(keyword) = &filters.keyword {
        if !keyword.trim().is_empty() {
            let pattern = format!("%{}%", keyword.trim());
            match filters.search_field.as_deref() {
                Some("game_name") => {
                    where_clauses.push(format!("g.\"游戏名称\" LIKE ?{}", query_params_dyn.len() + 1));
                    query_params_dyn.push(Box::new(pattern));
                }
                Some("storage_name") => {
                    where_clauses.push(format!("g.存储名称 LIKE ?{}", query_params_dyn.len() + 1));
                    query_params_dyn.push(Box::new(pattern));
                }
                _ => { // "both" or invalid/None
                    where_clauses.push(format!("(g.\"游戏名称\" LIKE ?{} OR g.存储名称 LIKE ?{})", query_params_dyn.len() + 1, query_params_dyn.len() + 2));
                    query_params_dyn.push(Box::new(pattern.clone()));
                    query_params_dyn.push(Box::new(pattern));
                }
            }
        }
    }

    // Develop name search (d.develop_name)
    if let Some(dev_name) = &filters.develop_name {
        if !dev_name.trim().is_empty() {
            where_clauses.push(format!("d.develop_name LIKE ?{}", query_params_dyn.len() + 1));
            query_params_dyn.push(Box::new(format!("%{}%", dev_name.trim())));
        }
    }
    
    // Tags search (AND logic: game must have ALL specified tags)
    if let Some(tags_to_search) = &filters.tags {
        if !tags_to_search.is_empty() {
            for (i, tag_name) in tags_to_search.iter().filter(|t| !t.trim().is_empty()).enumerate() {
                let param_idx = query_params_dyn.len() + 1;
                where_clauses.push(format!(
                    "EXISTS (SELECT 1 FROM game_tag_table gtt_f{idx} JOIN tag_table t_f{idx} ON gtt_f{idx}.tag_id = t_f{idx}.tag_id WHERE gtt_f{idx}.game_id = g.id AND t_f{idx}.tag_name = ?{p_idx})",
                    idx = i, p_idx = param_idx
                ));
                query_params_dyn.push(Box::new(tag_name.trim().to_string()));
            }
        }
    }

    // Status search (u."123_status", u.baidu_status)
    if let Some(status) = filters.status_123 {
        where_clauses.push(format!("u.\"123_status\" = ?{}", query_params_dyn.len() + 1));
        query_params_dyn.push(Box::new(status));
    }
    if let Some(status) = filters.status_baidu {
        where_clauses.push(format!("u.baidu_status = ?{}", query_params_dyn.len() + 1));
        query_params_dyn.push(Box::new(status));
    }
    
    // Size search (g.大小)
    if let Some(min_size) = filters.size_min_bytes {
        where_clauses.push(format!("g.大小 >= ?{}", query_params_dyn.len() + 1));
        query_params_dyn.push(Box::new(min_size));
    }
    if let Some(max_size) = filters.size_max_bytes {
        where_clauses.push(format!("g.大小 <= ?{}", query_params_dyn.len() + 1));
        query_params_dyn.push(Box::new(max_size));
    }

    // Update time search (u."123_update_time", u.baidu_update_time)
    let mut time_conditions: Vec<String> = Vec::new();
    if let Some(start_time) = &filters.update_time_start {
        let param_idx = query_params_dyn.len() + 1;
        time_conditions.push(format!("(u.\"123_update_time\" >= ?{0} OR u.baidu_update_time >= ?{0})", param_idx));
        query_params_dyn.push(Box::new(start_time.clone()));
    }
    if let Some(end_time) = &filters.update_time_end {
        let param_idx = query_params_dyn.len() + 1;
        time_conditions.push(format!("(u.\"123_update_time\" <= ?{0} OR u.baidu_update_time <= ?{0})", param_idx));
        query_params_dyn.push(Box::new(end_time.clone()));
    }
    if !time_conditions.is_empty() {
        where_clauses.push(format!("({})", time_conditions.join(" AND ")));
    }
    
    let where_sql = if where_clauses.is_empty() { String::new() } else { format!("WHERE {}", where_clauses.join(" AND ")) };

    let count_query_str = format!(
        "SELECT COUNT(DISTINCT g.id) \
         FROM galgame_info g \
         LEFT JOIN update_info u ON g.id = u.id \
         LEFT JOIN develops_table d ON g.develop_id = d.develop_id \
         {}", // Note: Joins for tags are not needed for count if tags filter with EXISTS
        where_sql
    );
    let params_for_count: Vec<&dyn ToSql> = query_params_dyn.iter().map(|p| p.as_ref()).collect();
    let total_items: i64 = conn.query_row(&count_query_str, &params_for_count[..], |row| row.get(0))
        .map_err(|e| format!("查询高级搜索结果总记录数失败 ({}): {}", count_query_str, e))?;

    let total_pages = if total_items == 0 { 1 } else { ((total_items as f64 / page_size as f64).ceil()) as i32 };
    let offset = (page_num - 1) * page_size;

    let select_query_str = format!(
       "SELECT g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称, \
        g.补充说明, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\", \
        g.develop_id, d.develop_name, \
        GROUP_CONCAT(DISTINCT tt.tag_name) AS game_tags \
        FROM galgame_info g \
        LEFT JOIN update_info u ON g.id = u.id \
        LEFT JOIN develops_table d ON g.develop_id = d.develop_id \
        LEFT JOIN game_tag_table gtt ON g.id = gtt.game_id \
        LEFT JOIN tag_table tt ON gtt.tag_id = tt.tag_id \
        {} \
        GROUP BY g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称, \
                 g.补充说明, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\", \
                 g.develop_id, d.develop_name \
        ORDER BY g.id ASC \
        LIMIT ?{} OFFSET ?{}",
        where_sql,
        query_params_dyn.len() + 1,
        query_params_dyn.len() + 2
    );
    
    let mut final_params_for_select = query_params_dyn;
    final_params_for_select.push(Box::new(page_size as i64)); // Ensure page_size and offset are of compatible types
    final_params_for_select.push(Box::new(offset as i64));
    
    let params_ref_select: Vec<&dyn ToSql> = final_params_for_select.iter().map(|p| p.as_ref()).collect();

    let mut stmt = conn.prepare(&select_query_str).map_err(|e| format!("准备高级搜索分页查询语句失败 ({}): {}", select_query_str, e))?;
    let game_iter = stmt.query_map(&params_ref_select[..], |row| row_to_game_info(row, &base_image_path)).map_err(|e| format!("执行高级搜索分页查询失败: {}", e))?;
    let games: Vec<GameInfo> = game_iter.collect::<SqlResult<Vec<GameInfo>>>().map_err(|e| format!("处理高级搜索查询结果失败: {}", e))?;

    Ok(PaginatedGamesResponse { games, total_pages, current_page: page_num, page_size, total_items })
}






