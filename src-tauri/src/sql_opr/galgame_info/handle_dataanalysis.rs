use rusqlite::{Connection, Result as SqlResult, params};
use serde::Serialize;
use tauri::AppHandle;
use crate::file_opr::parse::{get_toml_info, TomlInfo};
use std::path::Path;

#[derive(Serialize, Debug)]
pub struct TagGameCount {
    tag_name: String,
    game_count: i64,
}

#[derive(Serialize, Debug)]
pub struct DevelopGameCount {
    develop_name: String,
    game_count: i64,
}

#[tauri::command]
pub fn get_tag_game_count(app_handle: AppHandle) -> Result<Vec<TagGameCount>, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);
    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let query = "
        SELECT tt.tag_name, COUNT(gtt.game_id) as game_count
        FROM tag_table tt
        JOIN game_tag_table gtt ON tt.tag_id = gtt.tag_id
        WHERE tt.tag_name IS NOT NULL AND tt.tag_name != ''
        GROUP BY tt.tag_name
        ORDER BY game_count DESC, tt.tag_name ASC;
    ";

    let mut stmt = conn.prepare(query)
        .map_err(|e| format!("准备标签游戏数量查询语句失败: {}", e))?;
    
    let result_iter = stmt.query_map(params![], |row| {
        Ok(TagGameCount {
            tag_name: row.get(0)?,
            game_count: row.get(1)?,
        })
    }).map_err(|e| format!("执行标签游戏数量查询失败: {}", e))?;

    let tag_counts: Vec<TagGameCount> = result_iter
        .collect::<SqlResult<Vec<TagGameCount>>>()
        .map_err(|e| format!("处理标签游戏数量查询结果失败: {}", e))?;

    Ok(tag_counts)
}

#[tauri::command]
pub fn get_develop_game_count(app_handle: AppHandle) -> Result<Vec<DevelopGameCount>, String> {
    let toml_info: TomlInfo = get_toml_info(app_handle.clone())?;
    let db_path_str = toml_info.data_base_path;
    let db_path = Path::new(&db_path_str);
    if !db_path.exists() {
        return Err(format!("数据库文件不存在: {}", db_path_str));
    }

    let conn = Connection::open(db_path)
        .map_err(|e| format!("无法连接数据库 '{}': {}", db_path_str, e))?;

    let query = "
        SELECT dt.develop_name, COUNT(gi.id) as game_count
        FROM develops_table dt
        JOIN galgame_info gi ON dt.develop_id = gi.develop_id
        WHERE dt.develop_name IS NOT NULL AND dt.develop_name != ''
        GROUP BY dt.develop_name
        ORDER BY game_count DESC, dt.develop_name ASC;
    ";
    
    let mut stmt = conn.prepare(query)
        .map_err(|e| format!("准备开发商游戏数量查询语句失败: {}", e))?;

    let result_iter = stmt.query_map(params![], |row| {
        Ok(DevelopGameCount {
            develop_name: row.get(0)?,
            game_count: row.get(1)?,
        })
    }).map_err(|e| format!("执行开发商游戏数量查询失败: {}", e))?;

    let develop_counts: Vec<DevelopGameCount> = result_iter
        .collect::<SqlResult<Vec<DevelopGameCount>>>()
        .map_err(|e| format!("处理开发商游戏数量查询结果失败: {}", e))?;
        
    Ok(develop_counts)
}
