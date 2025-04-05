use std::path::{Path, PathBuf};
use std::fs;
use rusqlite::{Connection, Result as SqlResult, Error as SqlError};
// 引入 Tauri API 来获取应用路径和 AppHandle
use tauri::{AppHandle, Manager};
// 引入 toml 和 serde 用于处理 TOML 文件
use serde::{Deserialize, Serialize};
use toml; // 显式引入 toml crate

// 定义配置文件的名称
const CONFIG_FILE_NAME: &str = "config.toml";
// 定义数据库文件的名称
const DB_FILE_NAME: &str = "galgame_info.db";

// 新增：定义用于返回 TOML 信息的结构体
#[derive(Serialize, Deserialize, Debug)]
pub struct TomlInfo {
    pub data_base_path: String,
    pub background_path: String,
}

// 新增：定义用于解析 config.toml 中 [config] 表的结构体
#[derive(Serialize, Deserialize, Debug)]
struct ConfigSection {
    data_base_path: String,
    background_path: String,
}

// 新增：定义用于表示整个 config.toml 文件结构的结构体
#[derive(Serialize, Deserialize, Debug)]
struct AppConfig {
    config: ConfigSection,
}

/// 检查配置文件是否存在于应用数据目录中
#[tauri::command]
pub fn check_toml(app_handle: AppHandle) -> bool {
    // 修改为使用 Result 模式匹配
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

/// 初始化 SQLite 数据库和配置文件
#[tauri::command]
pub fn init_sqlite(app_handle: AppHandle) -> (bool, String) {
    // 修改为使用 Result 模式匹配
    let app_data_path = match app_handle.path().app_data_dir() {
        Ok(path) => path,
        Err(e) => {
            let error_msg = format!("获取应用数据目录失败: {}", e);
            return (false, error_msg);
        }
    };

    // 确保应用数据目录存在，如果不存在则创建
    if !app_data_path.exists() {
        if let Err(e) = fs::create_dir_all(&app_data_path) {
            let error_msg = format!("创建应用数据目录失败: {}", e);
            eprintln!("{}", error_msg);
            return (false, error_msg);
        }
    }

    let db_path = app_data_path.join(DB_FILE_NAME);
    println!("初始化数据库路径: {}", db_path.display()); // 用于调试

    // 尝试打开或创建数据库连接
    match Connection::open(&db_path) {
        Ok(conn) => {
            // 定义创建表的 SQL 语句
            let create_table_sql = "
            CREATE TABLE IF NOT EXISTS galgame_info (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                大小 INTEGER,
                生肉 INTEGER,
                压缩格式 INTEGER,
                压缩大小 INTEGER,
                上传时间 TEXT,
                密码 TEXT,
                存储名称 TEXT,
                补充说明 TEXT,
                特殊标签 TEXT,
                image_path TEXT,
                image_url TEXT,
                img_url_preview TEXT
            );";

            // 执行 SQL 语句来创建表
            match conn.execute(create_table_sql, []) {
                Ok(_) => {
                    println!("数据库表 'galgame_info' 初始化成功或已存在。");
                    // 数据库表创建成功后，创建标记文件 config.toml
                    let config_path = app_data_path.join(CONFIG_FILE_NAME);
                    // 获取数据库路径字符串并替换反斜杠
                    let db_path_str = db_path.display().to_string().replace("\\", "\\\\");
                    // 定义新的 config.toml 文件内容
                    let config_content = format!(
                        "[config]\ndata_base_path=\"{}\"\nbackground_path=\"default\"",
                        db_path_str // 使用处理过的数据库路径字符串
                    );
                    // 写入新的内容到 config.toml 表示初始化完成
                    match fs::write(&config_path, config_content) {
                         Ok(_) => {
                             println!("成功创建配置文件: {}", config_path.display());
                             (true, format!("数据库和配置初始化成功于 '{}'", app_data_path.display()))
                         }
                         Err(e) => {
                             let error_msg = format!("创建配置文件 '{}' 失败: {}", config_path.display(), e);
                             eprintln!("{}", error_msg);
                             // 即使数据库成功，但配置文件失败，整体视为初始化失败
                             (false, error_msg)
                         }
                    }
                }
                Err(e) => {
                    let error_msg = format!("创建数据库表失败: {}", e);
                    eprintln!("{}", error_msg);
                    (false, error_msg)
                }
            }
        }
        Err(e) => {
            let error_msg = format!("打开/创建数据库 '{}' 失败: {}", db_path.display(), e);
            eprintln!("{}", error_msg);
            (false, error_msg)
        }
    }
}

/// 获取 config.toml 文件中的信息
#[tauri::command]
pub fn get_toml_info(app_handle: AppHandle) -> Result<TomlInfo, String> {
    let app_data_path = app_handle.path().app_data_dir()
        .map_err(|e| format!("获取应用数据目录失败: {}", e))?;
    let config_path = app_data_path.join(CONFIG_FILE_NAME);

    if !config_path.exists() {
        return Err(format!("配置文件 '{}' 不存在", config_path.display()));
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("读取配置文件 '{}' 失败: {}", config_path.display(), e))?;

    // 解析整个 TOML 文件
    let app_config: AppConfig = toml::from_str(&content)
        .map_err(|e| format!("解析配置文件 '{}' 失败: {}", config_path.display(), e))?;

    // 从解析结果中提取所需信息
    Ok(TomlInfo {
        data_base_path: app_config.config.data_base_path,
        background_path: app_config.config.background_path,
    })
}

/// 更新 config.toml 文件中的信息
#[tauri::command]
pub fn update_toml(app_handle: AppHandle, new_db_path: String, new_bg_path: String) -> Result<(), String> {
    let app_data_path = app_handle.path().app_data_dir()
        .map_err(|e| format!("获取应用数据目录失败: {}", e))?;
    let config_path = app_data_path.join(CONFIG_FILE_NAME);

    // 为了安全起见，先读取现有内容，然后修改，最后写回
    // 这样可以保留 TOML 文件中可能存在的其他配置项
    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("读取配置文件 '{}' 失败: {}", config_path.display(), e))?;

    // 解析整个 TOML 文件为可变的值
    let mut config_value: toml::Value = toml::from_str(&content)
        .map_err(|e| format!("解析配置文件 '{}' 失败: {}", config_path.display(), e))?;

    // 定位到 [config] 表并更新字段
    if let Some(config_table) = config_value.get_mut("config").and_then(|v| v.as_table_mut()) {
        // 更新数据库路径，如果 new_db_path 不为空
        if !new_db_path.is_empty() {
             // 需要转义路径中的反斜杠，以便在 TOML 文件中正确表示 Windows 路径
            let escaped_db_path = new_db_path.replace("\\", "\\\\");
            config_table.insert("data_base_path".to_string(), toml::Value::String(escaped_db_path));
        }
        // 更新背景路径，如果 new_bg_path 不为空
        if !new_bg_path.is_empty() {
            // 背景路径通常不需要像数据库路径那样严格转义，除非它包含特殊字符
            config_table.insert("background_path".to_string(), toml::Value::String(new_bg_path));
        }
    } else {
        // 如果 [config] 表不存在，可以选择创建它或返回错误
        return Err(format!("配置文件 '{}' 中缺少 [config] 部分", config_path.display()));
        // 或者创建一个新的 [config] 表：
        // let mut new_config_table = toml::map::Map::new();
        // new_config_table.insert("data_base_path".to_string(), toml::Value::String(new_db_path.replace("\\", "\\\\")));
        // new_config_table.insert("background_path".to_string(), toml::Value::String(new_bg_path));
        // config_value.insert("config".to_string(), toml::Value::Table(new_config_table));
    }

    // 将更新后的配置序列化回 TOML 字符串
    let updated_content = toml::to_string_pretty(&config_value) // 使用 pretty 格式化输出
        .map_err(|e| format!("序列化配置失败: {}", e))?;

    // 将更新后的内容写回文件
    fs::write(&config_path, updated_content)
        .map_err(|e| format!("写入配置文件 '{}' 失败: {}", config_path.display(), e))?;

    println!("配置文件 '{}' 已更新", config_path.display());
    Ok(())
}
