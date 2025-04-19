use rusqlite::{Connection, Result as SqlResult, params, Error as RusqliteError, OptionalExtension};
use serde::Serialize;
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo}; // 引入获取配置的方法和结构体
use std::path::Path;

/// 代表数据库中一条 galgame 信息的结构体
#[derive(Serialize, Debug)]
pub struct GameInfo {
    id: i64,
    size: Option<i64>, // 大小
    raw: Option<i64>, // 生肉
    compression_format: Option<i64>, // 压缩格式
    compressed_size: Option<i64>, // 压缩大小
    upload_time: Option<String>, // 上传时间
    password: Option<String>, // 密码
    storage_name: Option<String>, // 存储名称
    description: Option<String>, // 补充说明
    special_tags: Option<String>, // 特殊标签
    image_name: Option<String>, // 图片文件名 (从 galgame_info 获取)
    full_image_path: Option<String>, // 拼接后的完整本地图片路径
    image_url: Option<String>, // 在线图片 URL
    img_url_preview: Option<String>, // 在线预览图片 URL
    game_name: Option<String>, // 新增：游戏名称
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






