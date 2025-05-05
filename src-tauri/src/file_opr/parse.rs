use rusqlite::Connection;
use std::fs;
// 引入 Tauri API 来获取应用路径和 AppHandle
use tauri::{AppHandle, Manager};
// 引入 toml 和 serde 用于处理 TOML 文件
use serde::{Deserialize, Serialize};
use toml; // 显式引入 toml crate

// 定义配置文件的名称
/// 应用程序配置文件的名称。
const CONFIG_FILE_NAME: &str = "config.toml";
// 定义数据库文件的名称
/// 应用程序数据库文件的名称。
const DB_FILE_NAME: &str = "galgame_info.db";

// 新增：定义背景配置结构体
/// 存储应用程序背景设置的配置。
#[derive(Serialize, Deserialize, Debug, Clone)] // 添加 Clone
pub struct BackgroundConfig {
    /// 背景图片的路径。 "default" 表示使用默认背景。
    pub background_path: String,
    /// 背景遮罩的黑色透明度 (0.0 到 1.0)。
    pub black_transparency: f64, // 使用 f64 存储浮点数
    /// 背景模糊度 (通常是一个正数，具体效果取决于实现)。
    pub ambiguity: f64,          // 使用 f64 存储浮点数
}

// 修改：ConfigSection 包含 BackgroundConfig
/// `config.toml` 文件中 `[config]` 部分的结构。
#[derive(Serialize, Deserialize, Debug)]
struct ConfigSection {
    /// 数据库文件的绝对路径。
    data_base_path: String,
    /// 背景相关的配置。
    background: BackgroundConfig, // 嵌套背景配置
}

// 修改：TomlInfo 包含 BackgroundConfig
/// 用于在 Tauri 命令中传递和返回配置信息的结构体。
#[derive(Serialize, Deserialize, Debug, Clone)] // 添加 Clone
pub struct TomlInfo {
    /// 数据库文件的绝对路径。
    pub data_base_path: String,
    /// 背景相关的配置。
    pub background: BackgroundConfig, // 嵌套背景配置
}

// 修改：AppConfig 包含更新后的 ConfigSection
/// `config.toml` 文件的顶层结构。
#[derive(Serialize, Deserialize, Debug)]
struct AppConfig {
    /// 包含所有应用程序配置的部分。
    config: ConfigSection,
}

/// 检查配置文件 (`config.toml`) 是否存在于应用程序的数据目录中。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄，用于访问应用程序路径。
///
/// # Returns
///
/// 如果配置文件存在则返回 `true`，否则返回 `false`。
#[tauri::command]
pub fn check_toml(app_handle: AppHandle) -> bool {
    match app_handle.path().app_data_dir() {
        Ok(app_data_path) => {
            let config_path = app_data_path.join(CONFIG_FILE_NAME);
            println!("检查配置文件路径: {}", config_path.display());
            config_path.exists()
        }
        Err(e) => {
            eprintln!("获取应用数据目录失败: {}", e);
            false
        }
    }
}

/// 初始化应用程序所需的 SQLite 数据库和配置文件。
///
/// 如果数据库或配置文件不存在，此函数将创建它们。
/// 它会创建 `galgame_info`, `update_info`, 和 `basic_info` 这三个表（如果尚不存在），并生成一个包含默认设置的 `config.toml` 文件。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄，用于访问应用程序路径。
///
/// # Returns
///
/// 如果初始化成功则返回 `Ok(())`，否则返回包含错误信息的 `Err(String)`。
#[tauri::command]
pub fn init_sqlite(app_handle: AppHandle) -> Result<(), String> { // 返回 Result
    let app_data_path = match app_handle.path().app_data_dir() {
        Ok(path) => path,
        Err(e) => {
            return Err(format!("获取应用数据目录失败: {}", e));
        }
    };

    if !app_data_path.exists() {
        if let Err(e) = fs::create_dir_all(&app_data_path) {
            let error_msg = format!("创建应用数据目录失败: {}", e);
            eprintln!("{}", error_msg);
            return Err(error_msg);
        }
    }

    let db_path = app_data_path.join(DB_FILE_NAME);
    println!("初始化数据库路径: {}", db_path.display());

    match Connection::open(&db_path) {
        Ok(conn) => {
            let create_galgame_info_sql = "
            CREATE TABLE IF NOT EXISTS galgame_info (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                大小 INTEGER,
                生肉 INTEGER,
                压缩格式 TEXT, -- Changed from INTEGER to TEXT
                压缩大小 INTEGER,
                上传时间 TEXT,
                密码 TEXT,
                存储名称 TEXT,
                补充说明 TEXT,
                特殊标签 TEXT,
                image_name TEXT, -- Changed from image_path
                image_url TEXT,
                img_url_preview TEXT,
                \"游戏名称\" TEXT -- Added
            );";

            let create_update_info_sql = "
            CREATE TABLE IF NOT EXISTS update_info (
                id INTEGER PRIMARY KEY, -- References galgame_info(id)
                \"123_status\" INTEGER,
                \"123_update_time\" TEXT,
                \"123_backup_type\" TEXT,
                \"123_explain\" TEXT,
                baidu_status INTEGER,
                baidu_update_time TEXT,
                baidu_explain TEXT,
                baidu_backup_type TEXT,
                FOREIGN KEY (id) REFERENCES galgame_info (id) ON DELETE CASCADE
            );";

            let create_basic_info_sql = "
            CREATE TABLE IF NOT EXISTS basic_info (
                image_path TEXT
            );";

            // Execute all create table statements
            match conn.execute_batch(
                &format!("{}; {}; {};",
                    create_galgame_info_sql,
                    create_update_info_sql,
                    create_basic_info_sql
                )
            ) {
                Ok(_) => {
                    println!("数据库表 'galgame_info', 'update_info', 'basic_info' 初始化成功或已存在。");
                    let config_path = app_data_path.join(CONFIG_FILE_NAME);
                    let db_path_str_for_toml = db_path.display().to_string();

                    let initial_config = AppConfig {
                        config: ConfigSection {
                            data_base_path: db_path_str_for_toml,
                            background: BackgroundConfig {
                                background_path: "default".to_string(),
                                black_transparency: 0.6,
                                ambiguity: 0.2,
                            },
                        },
                    };

                    match toml::to_string_pretty(&initial_config) {
                        Ok(toml_content) => {
                            match fs::write(&config_path, toml_content) {
                                Ok(_) => {
                                    println!("配置文件 '{}' 初始化成功。", config_path.display());
                                    Ok(()) // 返回成功
                                }
                                Err(e) => {
                                    let error_msg = format!("写入配置文件 '{}' 失败: {}", config_path.display(), e);
                                    eprintln!("{}", error_msg);
                                    Err(error_msg)
                                }
                            }
                        }
                        Err(e) => {
                            let error_msg = format!("序列化初始配置失败: {}", e);
                            eprintln!("{}", error_msg);
                            Err(error_msg)
                        }
                    }
                }
                Err(e) => {
                    let error_msg = format!("执行数据库表创建语句失败: {}", e);
                    eprintln!("{}", error_msg);
                    Err(error_msg)
                }
            }
        }
        Err(e) => {
            let error_msg = format!("打开或创建数据库 '{}' 失败: {}", db_path.display(), e);
            eprintln!("{}", error_msg);
            Err(error_msg)
        }
    }
}

/// 从 `config.toml` 文件中获取配置信息。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄，用于访问应用程序路径。
///
/// # Returns
///
/// 如果成功读取并解析配置文件，则返回包含配置信息的 `Ok(TomlInfo)`。
/// 如果文件不存在或发生读取/解析错误，则返回包含错误信息的 `Err(String)`。
#[tauri::command]
pub fn get_toml_info(app_handle: AppHandle) -> Result<TomlInfo, String> {
    let app_data_path = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取应用数据目录失败: {}", e))?;
    let config_path = app_data_path.join(CONFIG_FILE_NAME);

    if !config_path.exists() {
        return Err(format!("配置文件 '{}' 不存在", config_path.display()));
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("读取配置文件 '{}' 失败: {}", config_path.display(), e))?;

    let app_config: AppConfig = toml::from_str(&content)
        .map_err(|e| format!("解析配置文件 '{}' 失败: {}", config_path.display(), e))?;

    Ok(TomlInfo {
        data_base_path: app_config.config.data_base_path,
        background: app_config.config.background,
    })
}

/// 更新 `config.toml` 文件中的配置信息。
///
/// 此函数允许选择性地更新数据库路径、背景图片路径、背景透明度和背景模糊度。
/// 只有提供了值的字段才会被更新。
///
/// # Arguments
///
/// * `app_handle` - Tauri 应用程序句柄，用于访问应用程序路径。
/// * `new_db_path` - 可选的新数据库文件路径。
/// * `new_bg_path` - 可选的新背景图片路径。
/// * `new_transparency` - 可选的新背景黑色透明度。
/// * `new_ambiguity` - 可选的新背景模糊度。
///
/// # Returns
///
/// 如果更新成功则返回 `Ok(())`，否则返回包含错误信息的 `Err(String)`。
#[tauri::command]
pub fn update_toml(
    app_handle: AppHandle,
    new_db_path: Option<String>,
    new_bg_path: Option<String>,
    new_transparency: Option<f64>,
    new_ambiguity: Option<f64>,
) -> Result<(), String> {
    let app_data_path = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取应用数据目录失败: {}", e))?;
    let config_path = app_data_path.join(CONFIG_FILE_NAME);

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("读取配置文件 '{}' 失败: {}", config_path.display(), e))?;

    let mut config_value: toml::Value = toml::from_str(&content)
        .map_err(|e| format!("解析配置文件 '{}' 失败: {}", config_path.display(), e))?;

    let config_table = config_value
        .get_mut("config")
        .and_then(|v| v.as_table_mut())
        .ok_or_else(|| format!("配置文件 '{}' 中缺少 [config] 部分", config_path.display()))?;

    if let Some(db_path) = new_db_path {
        config_table.insert("data_base_path".to_string(), toml::Value::String(db_path));
    }

    let background_table = config_table
        .entry("background".to_string())
        .or_insert_with(|| toml::Value::Table(toml::map::Map::new()))
        .as_table_mut()
        .ok_or_else(|| format!("配置文件 '{}' 中 [config].background 不是一个表", config_path.display()))?;

    if let Some(bg_path) = new_bg_path {
        background_table.insert("background_path".to_string(), toml::Value::String(bg_path));
    }

    if let Some(transparency) = new_transparency {
        background_table.insert("black_transparency".to_string(), toml::Value::Float(transparency));
    }

    if let Some(ambiguity) = new_ambiguity {
        background_table.insert("ambiguity".to_string(), toml::Value::Float(ambiguity));
    }

    let updated_content = toml::to_string_pretty(&config_value)
        .map_err(|e| format!("序列化配置失败: {}", e))?;

    fs::write(&config_path, updated_content)
        .map_err(|e| format!("写入配置文件 '{}' 失败: {}", config_path.display(), e))?;

    println!("配置文件 '{}' 已更新", config_path.display());
    Ok(())
}
