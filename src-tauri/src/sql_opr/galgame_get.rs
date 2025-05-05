use rusqlite::{Connection, Result as SqlResult, params, Error as RusqliteError, OptionalExtension, ToSql};
use serde::{Serialize, Deserialize};
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo}; // 引入获取配置的方法和结构体
use std::path::Path;

/// 代表数据库中一条 galgame 信息的结构体
#[derive(Serialize, Debug, Clone)]
pub struct GameInfo {
    id: i64,
    size: Option<i64>, // 大小
    raw: Option<i64>, // 生肉
    compression_format: Option<String>, // 压缩格式 (类型已从 i64 修改为 String)
    compressed_size: Option<i64>, // 压缩大小
    upload_time: Option<String>, // 上传时间
    password: Option<String>, // 密码
    storage_name: Option<String>, // 存储名称
    description: Option<String>, // 补充说明
    special_tags: Option<String>, // 特殊标签
    image_name: Option<String>, // 图片文件名 (从 galgame_info 获取)
    full_image_path: Option<String>, // 新增：拼接后的完整本地图片路径
    image_url: Option<String>, // 在线图片 URL
    img_url_preview: Option<String>, // 在线预览图片 URL
    game_name: Option<String>, // 新增：游戏名称
}

/// 代表从 update_info 表获取的备份信息结构体 (临时内部使用)
#[derive(Debug, Default)] // 添加 Default trait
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
    full_image_path: Option<String>, // 新增：从 GameInfo 继承
    image_url: Option<String>,
    img_url_preview: Option<String>,
    game_name: Option<String>,
    // --- 从 BackupInfo (update_info 表) 添加 ---
    status_123: Option<i64>,
    update_time_123: Option<String>,
    backup_type_123: Option<String>,
    explain_123: Option<String>,
    status_baidu: Option<i64>, // 注意字段名与前端对应
    update_time_baidu: Option<String>, // 注意字段名与前端对应
    backup_type_baidu: Option<String>, // 注意字段名与前端对应
    explain_baidu: Option<String>, // 注意字段名与前端对应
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

// 新增：用于接收前端高级搜索条件的结构体
#[derive(Deserialize, Debug, Default)] // 添加 Default
pub struct AdvancedSearchFilters {
    keyword: Option<String>,
    search_field: Option<String>, // "game_name", "storage_name", "both"
    status_123: Option<i64>,      // 0 or 1
    status_baidu: Option<i64>,     // 0 or 1
    size_min_bytes: Option<i64>,
    size_max_bytes: Option<i64>,
    update_time_start: Option<String>, // "YYYY-MM-DD HH:MM:SS"
    update_time_end: Option<String>,   // "YYYY-MM-DD HH:MM:SS"
}

/// 从数据库获取分页后的游戏信息。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `page_num` - 请求的页码 (从 1 开始)。
/// * `page_size` - 每页显示的项目数量。
///
/// # Returns
///
/// 返回一个包含当前页游戏数据和分页信息的 `Result`。
#[tauri::command]
pub fn get_paginated_games(
    app_handle: AppHandle,
    page_num: i32,
    page_size: i32,
) -> Result<PaginatedGamesResponse, String> {
    if page_num < 1 || page_size < 1 {
        return Err("页码和每页大小必须是正数。".to_string());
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

    // 2.5 查询基础图片路径 (从 basic_info 表)
    let base_image_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info LIMIT 1",
        [],
        |row| row.get(0)
    ).optional() // 使用 optional() 处理可能没有行或查询结果为 NULL 的情况
     .map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    // 3. 计算总记录数
    let total_items: i64 = conn.query_row("SELECT COUNT(*) FROM galgame_info", [], |row| row.get(0))
        .map_err(|e| format!("查询总记录数失败: {}", e))?;

    // 4. 计算总页数
    let total_pages = if total_items == 0 {
        1 // 如果没有记录，总页数为 1
    } else {
        ((total_items as f64 / page_size as f64).ceil()) as i32
    };

    // 确保请求的页码不超过总页数 (如果需要严格限制)
    // if page_num > total_pages && total_items > 0 {
    //     return Err(format!("请求的页码 {} 超出总页数 {}", page_num, total_pages));
    // }

    // 5. 计算偏移量
    let offset = (page_num - 1) * page_size;

    // 6. 执行分页查询
    let query = "
        SELECT id, 大小, 生肉, 压缩格式, 压缩大小, 上传时间, 密码, 存储名称, 补充说明, 特殊标签, image_name, image_url, img_url_preview, \"游戏名称\"
        FROM galgame_info
        ORDER BY id ASC
        LIMIT ?1 OFFSET ?2;
    ";
    let mut stmt = conn.prepare(query)
        .map_err(|e| format!("准备分页查询语句失败: {}", e))?;

    let game_iter = stmt.query_map(params![page_size, offset], |row| {
        // 从数据库获取 image_name (第 11 列，索引 10)
        let image_name: Option<String> = row.get(10)?;
        // 根据基础路径和图片名称拼接完整路径
        let full_image_path = match (&base_image_path, &image_name) {
            // 仅当基础路径和图片名称都存在且图片名称不为空时才拼接
            (Some(base), Some(name)) if !name.is_empty() => {
                Some(Path::new(base).join(name).to_string_lossy().into_owned())
            },
            _ => None, // 其他情况，完整路径为 None
        };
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
            special_tags: row.get(9)?,
            image_name, // 存储从数据库获取的 image_name
            full_image_path, // 存储拼接后的完整路径
            image_url: row.get(11)?, // image_url 现在是第 12 列，索引 11
            img_url_preview: row.get(12)?, // img_url_preview 现在是第 13 列，索引 12
            game_name: row.get(13)?, // game_name 现在是第 14 列，索引 13
        })
    }).map_err(|e| format!("执行分页查询失败: {}", e))?;

    let games: Vec<GameInfo> = game_iter.collect::<SqlResult<Vec<GameInfo>>>()
        .map_err(|e| format!("处理查询结果失败: {}", e))?;

    // 7. 构建并返回响应
    Ok(PaginatedGamesResponse {
        games,
        total_pages,
        current_page: page_num,
        page_size,
        total_items,
    })
}

/// 根据游戏名称（模糊搜索）从数据库获取分页后的游戏信息。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄。
/// * `search_term` - 用于模糊搜索的游戏名称。
/// * `page_num` - 请求的页码 (从 1 开始)。
/// * `page_size` - 每页显示的项目数量。
///
/// # Returns
///
/// 返回一个包含当前页游戏数据和分页信息的 `Result`。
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
        println!("搜索词为空，调用 get_paginated_games");
        return get_paginated_games(app_handle, page_num, page_size);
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

    // 2.5 查询基础图片路径 (同样需要在这里查询)
    let base_image_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info LIMIT 1",
        [],
        |row| row.get(0)
    ).optional()
     .map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    // 构建模糊搜索模式
    let search_pattern = format!("%{}%", search_term);

    // 3. 计算满足条件的总记录数
    let total_items: i64 = conn.query_row(
        "SELECT COUNT(*) FROM galgame_info WHERE \"游戏名称\" LIKE ?1",
        params![&search_pattern],
        |row| row.get(0)
    ).map_err(|e| format!("查询搜索结果总记录数失败: {}", e))?;

    // 4. 计算总页数
    let total_pages = if total_items == 0 {
        1
    } else {
        ((total_items as f64 / page_size as f64).ceil()) as i32
    };

    // 5. 计算偏移量
    let offset = (page_num - 1) * page_size;

    // 6. 执行分页查询 (带搜索条件)
    let query = "
        SELECT id, 大小, 生肉, 压缩格式, 压缩大小, 上传时间, 密码, 存储名称, 补充说明, 特殊标签, image_name, image_url, img_url_preview, \"游戏名称\"
        FROM galgame_info
        WHERE \"游戏名称\" LIKE ?1
        ORDER BY id ASC
        LIMIT ?2 OFFSET ?3;
    ";
    let mut stmt = conn.prepare(query)
        .map_err(|e| format!("准备搜索分页查询语句失败: {}", e))?;

    let game_iter = stmt.query_map(params![&search_pattern, page_size, offset], |row| {
        // 从数据库获取 image_name (第 11 列，索引 10)
        let image_name: Option<String> = row.get(10)?;
        // 根据基础路径和图片名称拼接完整路径
        let full_image_path = match (&base_image_path, &image_name) {
            (Some(base), Some(name)) if !name.is_empty() => {
                Some(Path::new(base).join(name).to_string_lossy().into_owned())
            },
            _ => None,
        };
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
            special_tags: row.get(9)?,
            image_name, // 存储从数据库获取的 image_name
            full_image_path, // 存储拼接后的完整路径
            image_url: row.get(11)?, // image_url 现在是第 12 列，索引 11
            img_url_preview: row.get(12)?, // img_url_preview 现在是第 13 列，索引 12
            // 处理 "游戏名称" 可能不存在的情况 (第 14 列，索引 13)
            game_name: row.get::<_, Option<String>>(13).unwrap_or(None),
        })
    }).map_err(|e| format!("执行搜索分页查询失败: {}", e))?;

    // 收集结果
    let games_result: Result<Vec<GameInfo>, RusqliteError> = game_iter.collect();
    let games = games_result.map_err(|e| format!("处理搜索查询结果失败: {}", e))?;

    // 7. 构建并返回响应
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

    // 3. 查询基础图片路径
    let base_image_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info LIMIT 1",
        [],
        |row| row.get(0)
    ).optional()
     .map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    // 4. 查询 galgame_info 表
    let game_info_query = "
        SELECT id, 大小, 生肉, 压缩格式, 压缩大小, 上传时间, 密码, 存储名称, 补充说明, 特殊标签, image_name, image_url, img_url_preview, \"游戏名称\"
        FROM galgame_info
        WHERE id = ?1;
    ";
    let game_info_result = conn.query_row(game_info_query, params![id], |row| {
        let image_name: Option<String> = row.get(10)?;
        let full_image_path = match (&base_image_path, &image_name) {
            (Some(base), Some(name)) if !name.is_empty() => {
                Some(Path::new(base).join(name).to_string_lossy().into_owned())
            },
            _ => None,
        };
        Ok(GameInfo { // 先映射到 GameInfo
            id: row.get(0)?,
            size: row.get(1)?,
            raw: row.get(2)?,
            compression_format: row.get(3)?,
            compressed_size: row.get(4)?,
            upload_time: row.get(5)?,
            password: row.get(6)?,
            storage_name: row.get(7)?,
            description: row.get(8)?,
            special_tags: row.get(9)?,
            image_name,
            full_image_path, // 存储拼接后的完整路径
            image_url: row.get(11)?,
            img_url_preview: row.get(12)?,
            game_name: row.get(13)?,
        })
    }).optional(); // 使用 optional 处理找不到记录的情况

    let game_info = match game_info_result {
        Ok(Some(info)) => info,
        Ok(None) => return Ok(None), // 游戏不存在，返回 Ok(None)
        Err(e) => return Err(format!("查询 galgame_info 失败 (ID: {}): {}", id, e)),
    };

    // 5. 查询 update_info 表
    let backup_info_query = r#"
        SELECT "123_status", "123_update_time", "123_backup_type", "123_explain", baidu_status, baidu_update_time, baidu_backup_type, baidu_explain
        FROM update_info
        WHERE id = ?1;
    "#;
    let backup_info_result = conn.query_row(backup_info_query, params![id], |row| {
        Ok(BackupInfo {
            status_123: row.get(0)?,
            update_time_123: row.get(1)?,
            backup_type_123: row.get(2)?,
            explain_123: row.get(3)?,
            status_baidu: row.get(4)?, // 直接使用 status_baidu
            update_time_baidu: row.get(5)?, // 直接使用 update_time_baidu
            backup_type_baidu: row.get(6)?, // 直接使用 backup_type_baidu
            explain_baidu: row.get(7)?, // 直接使用 explain_baidu
        })
    }).optional(); // 使用 optional 处理可能没有备份信息的情况

    let backup_info = match backup_info_result {
        Ok(Some(info)) => info,
        Ok(None) => BackupInfo::default(), // 如果没有备份信息，使用默认值
        Err(e) => {
            // 如果查询 update_info 出错，可以选择记录日志并继续，或者返回错误
            eprintln!("查询 update_info 失败 (ID: {}): {}", id, e);
            BackupInfo::default() // 这里选择继续，返回默认备份信息
            // 或者返回错误: return Err(format!("查询 update_info 失败 (ID: {}): {}", id, e));
        }
    };

    // 6. 合并信息到 GameDetails
    let details = GameDetails {
        // 从 game_info 复制字段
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
        full_image_path: game_info.full_image_path, // 复制 full_image_path
        image_url: game_info.image_url,
        img_url_preview: game_info.img_url_preview,
        game_name: game_info.game_name,
        // 从 backup_info 复制字段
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

// 新增：高级搜索命令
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

    // 2.5 查询基础图片路径
    let base_image_path: Option<String> = conn.query_row(
        "SELECT image_path FROM basic_info LIMIT 1",
        [],
        |row| row.get(0)
    ).optional()
     .map_err(|e| format!("查询基础图片路径失败: {}", e))?;

    // 3. 构建 WHERE 子句和参数
    let mut where_clauses: Vec<String> = Vec::new();
    let mut query_params: Vec<Box<dyn ToSql>> = Vec::new();

    // 关键字搜索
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

    // 123 状态
    if let Some(status) = filters.status_123 {
        // 只有当 update_info 存在对应记录且状态匹配时才返回
        where_clauses.push(format!("u.\"123_status\" = ?{}", query_params.len() + 1));
        query_params.push(Box::new(status));
    }

    // Baidu 状态
    if let Some(status) = filters.status_baidu {
        where_clauses.push(format!("u.baidu_status = ?{}", query_params.len() + 1));
        query_params.push(Box::new(status));
    }

    // 游戏大小
    if let Some(min_size) = filters.size_min_bytes {
        where_clauses.push(format!("g.大小 >= ?{}", query_params.len() + 1));
        query_params.push(Box::new(min_size));
    }
    if let Some(max_size) = filters.size_max_bytes {
        where_clauses.push(format!("g.大小 <= ?{}", query_params.len() + 1));
        query_params.push(Box::new(max_size));
    }

    // 备份更新时间 (检查 123 或 Baidu 的更新时间)
    let mut time_conditions: Vec<String> = Vec::new();
    if let Some(start_time) = &filters.update_time_start {
        let start_param_index = query_params.len() + 1;
        time_conditions.push(format!("(u.\"123_update_time\" >= ?{} OR u.baidu_update_time >= ?{0})", start_param_index));
        query_params.push(Box::new(start_time.clone()));
    }
    if let Some(end_time) = &filters.update_time_end {
        let end_param_index = query_params.len() + 1;
        time_conditions.push(format!("(u.\"123_update_time\" <= ?{} OR u.baidu_update_time <= ?{0})", end_param_index));
        query_params.push(Box::new(end_time.clone()));
    }
    if !time_conditions.is_empty() {
        where_clauses.push(format!("({})", time_conditions.join(" AND ")));
    }

    // 组合 WHERE 子句
    let where_sql = if where_clauses.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", where_clauses.join(" AND "))
    };

    // 4. 计算满足条件的总记录数
    // 注意：需要 LEFT JOIN 以包含所有 galgame_info，即使 update_info 中没有对应项，
    // 但 WHERE 子句中对 u 表字段的筛选会隐式地要求 JOIN 成功（除非是用 IS NULL）。
    // 如果状态筛选是可选的（比如允许 NULL），查询会更复杂。
    // 目前的逻辑是，如果筛选了备份状态或时间，则必须在 update_info 中有匹配项。
    let count_query = format!(
        "SELECT COUNT(DISTINCT g.id) FROM galgame_info g LEFT JOIN update_info u ON g.id = u.id {}",
        where_sql
    );
    // 修改：将 Box<dyn ToSql> 转换为 &[&dyn ToSql]
    let params_ref: Vec<&dyn ToSql> = query_params.iter().map(|p| p.as_ref() as &dyn ToSql).collect();
    let total_items: i64 = conn.query_row(&count_query, &params_ref[..], |row| row.get(0))
        // 修改：移除参数列表的 Debug 打印
        .map_err(|e| format!("查询高级搜索结果总记录数失败: {}", e))?;


    // 5. 计算总页数
    let total_pages = if total_items == 0 {
        1
    } else {
        ((total_items as f64 / page_size as f64).ceil()) as i32
    };

    // 6. 计算偏移量
    let offset = (page_num - 1) * page_size;

    // 7. 执行分页查询 (带搜索条件)
    // 使用 LEFT JOIN 获取所有 galgame 信息，即使 update_info 中没有匹配项
    // 但 WHERE 条件会根据需要过滤
    let select_query = format!("SELECT DISTINCT g.id, g.大小, g.生肉, g.压缩格式, g.压缩大小, g.上传时间, g.密码, g.存储名称, g.补充说明, g.特殊标签, g.image_name, g.image_url, g.img_url_preview, g.\"游戏名称\" \n        FROM galgame_info g \n        LEFT JOIN update_info u ON g.id = u.id \n        {} \n        ORDER BY g.id ASC \n        LIMIT ?{} OFFSET ?{};",
        where_sql,
        query_params.len() + 1, // LIMIT param index
        query_params.len() + 2  // OFFSET param index
    );

    let mut final_params = query_params;
    final_params.push(Box::new(page_size));
    final_params.push(Box::new(offset));

    // 修改：将 Box<dyn ToSql> 转换为 &[&dyn ToSql]
    let final_params_ref: Vec<&dyn ToSql> = final_params.iter().map(|p| p.as_ref() as &dyn ToSql).collect();
    let mut stmt = conn.prepare(&select_query)
        // 修改：移除参数列表的 Debug 打印
        .map_err(|e| format!("准备高级搜索分页查询语句失败: {}", e))?;

    let game_iter = stmt.query_map(&final_params_ref[..], |row| {
        let image_name: Option<String> = row.get(10)?;
        let full_image_path = match (&base_image_path, &image_name) {
            (Some(base), Some(name)) if !name.is_empty() => {
                Some(Path::new(base).join(name).to_string_lossy().into_owned())
            },
            _ => None,
        };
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
            special_tags: row.get(9)?,
            image_name,
            full_image_path,
            image_url: row.get(11)?,
            img_url_preview: row.get(12)?,
            game_name: row.get(13)?,
        })
    }).map_err(|e| format!("执行高级搜索分页查询失败: {}", e))?;

    // 收集结果
    let games: Vec<GameInfo> = game_iter.collect::<SqlResult<Vec<GameInfo>>>()
        .map_err(|e| format!("处理高级搜索查询结果失败: {}", e))?;

    // 8. 构建并返回响应
    Ok(PaginatedGamesResponse {
        games,
        total_pages,
        current_page: page_num,
        page_size,
        total_items,
    })
}






