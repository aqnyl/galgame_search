use serde::Serialize;
use std::fs;
use std::path::Path;
use chrono::Local;
use walkdir::WalkDir;

// --- 返回结构体定义 ---

#[derive(Serialize, Debug)]
pub struct GameParseResult {
    game_name: String,
    size: u64, // 单位：字节
    upload_time: String, // 格式: YYYY-MM-DD HH:mm:ss
    password: String,
}

#[derive(Serialize, Debug)]
pub struct BackupParseResult {
    storage_name: String,
    compression_format: String,
    compressed_size: u64, // 单位：字节
}

#[derive(Serialize, Debug)]
pub struct ImageParseResult {
    image_name: String, // 包含后缀
}

// --- 辅助函数：计算目录大小 ---
fn calculate_dir_size(path: &Path) -> u64 {
    WalkDir::new(path)
        .min_depth(1) // 不包括根目录本身
        .into_iter()
        .filter_map(|entry| entry.ok()) // 忽略读取错误
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| entry.metadata().ok()) // 忽略元数据错误
        .map(|metadata| metadata.len())
        .sum()
}


// --- Tauri 命令 ---

/// 根据路径检测游戏信息 (必须是目录)
/// 检测游戏名称为传入目录名称，游戏大小单位byte，上传时间为当天日期，密码wocaijiujiula
#[tauri::command]
pub fn file_parse_galgame(path_str: String) -> Result<GameParseResult, String> {
    let path = Path::new(&path_str);

    if !path.exists() {
        return Err(format!("路径不存在: {}", path_str));
    }
    if !path.is_dir() {
        return Err(format!("路径必须是一个目录: {}", path_str));
    }

    let game_name = path.file_name()
        .and_then(|name| name.to_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("无法获取目录名称: {}", path_str))?;

    let size = calculate_dir_size(path);

    let upload_time = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let password = "wocaijiujiula".to_string();

    Ok(GameParseResult {
        game_name,
        size,
        upload_time,
        password,
    })
}

/// 根据路径检测备份信息 (文件或目录)
/// 检测存储名称为传入目录/文件名称，压缩格式文件则格式为后缀文件夹则为restic，压缩大小单位byte
#[tauri::command]
pub fn file_parse_backup_info(path_str: String) -> Result<BackupParseResult, String> {
    let path = Path::new(&path_str);

    if !path.exists() {
        return Err(format!("路径不存在: {}", path_str));
    }

    let storage_name = path.file_name()
        .and_then(|name| name.to_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("无法获取名称: {}", path_str))?;

    let (compression_format, compressed_size) = if path.is_file() {
        let format = path.extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase()) // 转小写以统一格式
            .unwrap_or_else(|| "other".to_string()); // 没有后缀默认为 other

        let size = fs::metadata(path)
            .map_err(|e| format!("无法获取文件元数据 '{}': {}", path_str, e))?
            .len();
        (format, size)
    } else if path.is_dir() {
        let format = "restic".to_string();
        let size = calculate_dir_size(path);
        (format, size)
    } else {
        return Err(format!("路径既不是文件也不是目录: {}", path_str));
    };

    Ok(BackupParseResult {
        storage_name,
        compression_format,
        compressed_size,
    })
}

/// 根据路径检测图片信息 (必须是文件)
/// 检测图片名称包含后缀
#[tauri::command]
pub fn file_parse_image(path_str: String) -> Result<ImageParseResult, String> {
    let path = Path::new(&path_str);

    if !path.exists() {
        return Err(format!("路径不存在: {}", path_str));
    }
    if !path.is_file() {
        return Err(format!("路径必须是一个文件: {}", path_str));
    }

    let image_name = path.file_name()
        .and_then(|name| name.to_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("无法获取文件名称: {}", path_str))?;

    Ok(ImageParseResult { image_name })
}
