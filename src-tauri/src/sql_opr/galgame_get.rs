use rusqlite::{Connection, Result as SqlResult, params, Error as RusqliteError, OptionalExtension};
use serde::Serialize;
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






