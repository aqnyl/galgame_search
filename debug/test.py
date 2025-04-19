import sqlite3
import os
import sys

# --- 配置 ---
db_path = r"C:\Users\Administrator\AppData\Roaming\com.galgame_search.app\galgame_info.db"
# 重要：请确认这是正确的图片基础目录路径！
# 从你的 SELECT 查询结果推断，路径似乎指向 _review 文件夹下的具体文件
# 所以基础路径应该是 D:\work_folder\project_code\galgame_search\resources\galgame_images_review\
# 如果你的原始意图是 D:\...\galgame_images，请修改这里
base_image_directory = r"D:\work_folder\project_code\galgame_search\resources\galgame_images_review" + "\\"

# --- 数据库操作 ---
conn = None # 初始化连接变量
try:
    print(f"正在连接到数据库: {db_path}")
    conn = sqlite3.connect(db_path)
    cursor = conn.cursor()
    print("数据库连接成功。")

    # --- 1. 创建 basic_info 表 (如果不存在) ---
    print("正在创建 basic_info 表 (如果不存在)...")
    cursor.execute('''
        CREATE TABLE IF NOT EXISTS basic_info (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            image_path TEXT NOT NULL UNIQUE
        )
    ''')
    print("basic_info 表检查/创建完成。")

    # --- 2. 在 basic_info 中插入基础图片路径 (如果不存在) ---
    print(f"正在检查/插入基础图片路径到 basic_info: {base_image_directory}")
    cursor.execute("SELECT COUNT(*) FROM basic_info WHERE image_path = ?", (base_image_directory,))
    if cursor.fetchone()[0] == 0:
        cursor.execute("INSERT INTO basic_info (image_path) VALUES (?)", (base_image_directory,))
        print("基础图片路径已插入。")
    else:
        print("基础图片路径已存在于 basic_info。")

    # --- 3. 修改 galgame_info 表 ---
    # SQLite 修改表结构（特别是删除列）的最佳实践是重新创建表
    print("开始修改 galgame_info 表结构...")

    # 检查新列是否已存在，防止重复执行脚本出错
    cursor.execute("PRAGMA table_info(galgame_info)")
    columns = [info[1] for info in cursor.fetchall()]
    if 'image_name' in columns and 'image_path' not in columns:
         print("galgame_info 表结构似乎已经更新过，跳过修改步骤。")
    elif 'image_path' not in columns:
         print("错误：原始 'image_path' 列未在 galgame_info 表中找到。无法继续。")
         sys.exit(1) # 退出脚本
    else:
        # 3.1 创建一个具有新结构的临时表
        print("  创建临时表 galgame_info_temp...")
        # 注意：确保这里的列定义与原表完全一致，除了 image_path -> image_name
        cursor.execute('''
            CREATE TABLE galgame_info_temp (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                "大小" INTEGER,
                "生肉" INTEGER,
                "压缩格式" INTEGER,
                "压缩大小" INTEGER,
                "上传时间" TEXT,
                "密码" TEXT,
                "存储名称" TEXT,
                "补充说明" TEXT,
                "特殊标签" TEXT,
                image_name TEXT, -- 新增列
                image_url TEXT,
                img_url_preview TEXT,
                "游戏名称" TEXT
            )
        ''')

        # 3.2 从旧表中选择数据
        print("  从旧表 galgame_info 读取数据...")
        # 选择所有需要的列，包括旧的 image_path
        cursor.execute('''
            SELECT
                id, "大小", "生肉", "压缩格式", "压缩大小", "上传时间", "密码",
                "存储名称", "补充说明", "特殊标签", image_path, image_url,
                img_url_preview, "游戏名称"
            FROM galgame_info
        ''')
        rows = cursor.fetchall()
        print(f"  读取到 {len(rows)} 条记录。")

        # 3.3 将数据插入到新表，转换 image_path 为 image_name
        print("  转换数据并插入到临时表 galgame_info_temp...")
        count = 0
        for row in rows:
            # 解包旧行数据
            (id_val, size_val, raw_val, comp_fmt_val, comp_size_val, upload_time_val,
             pass_val, store_name_val, desc_val, tag_val, old_image_path,
             image_url_val, preview_url_val, game_name_val) = row

            # 从旧路径提取文件名
            image_name_val = None
            if old_image_path:
                try:
                    image_name_val = os.path.basename(old_image_path)
                except Exception as e:
                    print(f"警告：无法从路径 '{old_image_path}' 提取文件名 (ID: {id_val}): {e}")
                    image_name_val = old_image_path # 保留原始值以防万一

            # 准备插入新表的数据元组 (注意顺序和列数)
            new_row_data = (
                id_val, size_val, raw_val, comp_fmt_val, comp_size_val, upload_time_val,
                pass_val, store_name_val, desc_val, tag_val, image_name_val, # 使用提取的文件名
                image_url_val, preview_url_val, game_name_val
            )

            # 插入新表
            cursor.execute('''
                INSERT INTO galgame_info_temp (
                    id, "大小", "生肉", "压缩格式", "压缩大小", "上传时间", "密码",
                    "存储名称", "补充说明", "特殊标签", image_name, image_url,
                    img_url_preview, "游戏名称"
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ''', new_row_data)
            count += 1
            if count % 100 == 0: # 每处理100条打印一次进度
                print(f"    已处理 {count}/{len(rows)} 条...")

        print(f"  完成 {count} 条记录的转换和插入。")

        # 3.4 删除旧表
        print("  删除旧表 galgame_info...")
        cursor.execute('DROP TABLE galgame_info')

        # 3.5 重命名临时表
        print("  重命名临时表 galgame_info_temp 为 galgame_info...")
        cursor.execute('ALTER TABLE galgame_info_temp RENAME TO galgame_info')

        print("galgame_info 表结构修改完成。")

    # --- 4. 提交事务 ---
    print("正在提交数据库更改...")
    conn.commit()
    print("数据库更改已成功提交！")

except sqlite3.Error as e:
    print(f"发生数据库错误: {e}")
    if conn:
        print("正在回滚更改...")
        conn.rollback()
except Exception as e:
    print(f"发生意外错误: {e}")
    if conn:
        print("正在回滚更改...")
        conn.rollback()
finally:
    # --- 5. 关闭连接 ---
    if conn:
        conn.close()
        print("数据库连接已关闭。")