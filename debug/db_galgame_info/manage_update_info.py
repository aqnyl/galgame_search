#!/usr/bin/env python
# -*- coding: utf-8 -*-

"""
================================================================================
管理 'update_info' 表格的创建与数据填充 (galgame_info.db)

文件目的：
本文件用于为 galgame_info.db 数据库自动创建 'update_info' 表格并填充预定义的模拟数据。
它依赖于 'galgame_info' 表中预先存在的对应 ID。
遵循规范与约定进行设计，可单独执行进行调试（需确保依赖数据存在），也可由协调脚本调用。
================================================================================
"""

import sqlite3
import os

# 预定义的 update_info 表模拟数据列表 (20条记录)
# 每条记录包含字段:
# id, "123_status", "123_update_time", "123_backup_type", "123_explain",
# baidu_status, baidu_update_time, baidu_explain, baidu_backup_type
# 'id' 必须与 'galgame_info' 表中已存在的 id 对应 (1-20)
PREDEFINED_UPDATE_INFO_DATA = [
    (1, 0, None, None, None, 0, None, None, None), (2, 0, None, None, None, 0, None, None, None),
    (3, 0, None, None, None, 0, None, None, None), (4, 0, None, None, None, 0, None, None, None),
    (5, 0, None, None, None, 0, None, None, None), (6, 0, None, None, None, 0, None, None, None),
    (7, 0, None, None, None, 0, None, None, None), (8, 0, None, None, None, 0, None, None, None),
    (9, 0, None, None, None, 0, None, None, None), (10, 0, None, None, None, 0, None, None, None),
    (11, 0, None, None, None, 0, None, None, None), (12, 0, None, None, None, 0, None, None, None),
    (13, 0, None, None, None, 0, None, None, None), (14, 0, None, None, None, 0, None, None, None),
    (15, 0, None, None, None, 0, None, None, None), (16, 0, None, None, None, 0, None, None, None),
    (17, 0, None, None, None, 0, None, None, None), (18, 0, None, None, None, 0, None, None, None),
    (19, 0, None, None, None, 0, None, None, None), (20, 0, None, None, None, 0, None, None, None)
]

class UpdateInfoManager:
    """
    管理 'update_info' 表格的创建和数据填充。
    """
    def __init__(self, table_name: str, db_path: str):
        if not table_name:
            raise ValueError("Table name cannot be empty.")
        if not db_path:
            raise ValueError("Database path cannot be empty.")

        self.table_name = table_name
        self.db_path = db_path
        print(f"初始化 UpdateInfoManager: 表名='{self.table_name}', 数据库路径='{self.db_path}'")
        self._ensure_db_directory()

    def _ensure_db_directory(self):
        """确保数据库文件所在的目录存在。"""
        db_dir = os.path.dirname(self.db_path)
        if db_dir and not os.path.exists(db_dir):
            print(f"数据库目录 '{db_dir}' 不存在，正在创建...")
            try:
                os.makedirs(db_dir, exist_ok=True)
                print(f"目录 '{db_dir}' 创建成功。")
            except OSError as e:
                print(f"错误：无法创建目录 '{db_dir}': {e}")
                raise

    def create_table(self):
        """
        连接到 SQLite 数据库，删除已存在的同名表格（如果存在），
        然后根据定义的模式创建新的 'update_info' 表格，包含外键约束。
        """
        print(f"尝试在 '{self.db_path}' 中创建表格 '{self.table_name}'...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()
                cursor.execute("PRAGMA foreign_keys = ON;") # 确保外键约束被 SQLite 强制执行
                cursor.execute(f"DROP TABLE IF EXISTS \"{self.table_name}\"")
                print(f"表格 '{self.table_name}' (如果存在) 已被删除。")

                create_table_sql = f"""
                CREATE TABLE "{self.table_name}" (
                    id INTEGER PRIMARY KEY,
                    "123_status" INTEGER,
                    "123_update_time" TEXT,
                    "123_backup_type" TEXT,
                    "123_explain" TEXT,
                    baidu_status INTEGER,
                    baidu_update_time TEXT,
                    baidu_explain TEXT,
                    baidu_backup_type TEXT,
                    FOREIGN KEY (id) REFERENCES galgame_info(id)
                        ON DELETE CASCADE
                        ON UPDATE CASCADE
                );
                """
                cursor.execute(create_table_sql)
                print(f"表格 '{self.table_name}' 创建成功，包含外键约束引用 'galgame_info'。")
        except sqlite3.Error as e:
            print(f"数据库错误 (创建 update_info 表格时): {e}")
            raise
        except Exception as e:
            print(f"发生意外错误 (创建 update_info 表格时): {e}")
            raise

    def populate_table(self, num_records: int = 20):
        """
        向 'update_info' 表格中填充预定义模拟数据。
        依赖 'galgame_info' 表中已存在的对应 id。
        """
        if num_records <= 0:
            print("要插入的记录数必须大于 0。")
            return

        print(f"尝试向表格 '{self.table_name}' 填充最多 {num_records} 条预定义模拟数据...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()
                cursor.execute("PRAGMA foreign_keys = ON;")
                insert_sql = f"""
                INSERT INTO "{self.table_name}" (
                    id, "123_status", "123_update_time", "123_backup_type", "123_explain",
                    baidu_status, baidu_update_time, baidu_explain, baidu_backup_type
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?);
                """
                records_to_insert = PREDEFINED_UPDATE_INFO_DATA[:num_records]
                if not records_to_insert:
                    print("没有可用的预定义数据来填充表格 update_info。")
                    return

                if num_records > len(PREDEFINED_UPDATE_INFO_DATA):
                    print(f"警告: 请求插入 {num_records} 条记录到 update_info，但只有 {len(PREDEFINED_UPDATE_INFO_DATA)} 条预定义数据可用。将插入所有可用的数据。")

                records_inserted_count = 0
                for i, data_tuple in enumerate(records_to_insert):
                    try:
                        cursor.execute(insert_sql, data_tuple)
                        records_inserted_count += 1
                    except sqlite3.IntegrityError as ie:
                        print(f"  警告：插入记录到 update_info (id={data_tuple[0]}) 时发生完整性错误 (可能是 galgame_info 中缺少对应 id 或其他约束冲突): {ie}。跳过此条记录。")
                    except sqlite3.Error as e:
                        print(f"  错误：插入记录 {i+1} (id={data_tuple[0]}) 到 update_info 时发生数据库错误: {e}")
                
                if records_inserted_count > 0:
                    print(f"成功向表格 '{self.table_name}' 插入了 {records_inserted_count} 条模拟数据。")
                else:
                    print(f"未能向表格 '{self.table_name}' 插入任何模拟数据 (可能是由于外键约束失败或所有数据已跳过)。")
        except sqlite3.Error as e:
            print(f"数据库错误 (填充 update_info 数据时): {e}")
            raise
        except Exception as e:
            print(f"发生意外错误 (填充 update_info 数据时): {e}")
            raise

def setup_table(table_name: str, db_path: str, num_records_to_populate: int):
    """核心函数：实例化表格管理器并执行创建和填充操作。"""
    print("-" * 60)
    print(f"开始设置表格 '{table_name}' in '{db_path}'")
    print("-" * 60)
    try:
        manager = UpdateInfoManager(table_name=table_name, db_path=db_path)
        manager.create_table()
        manager.populate_table(num_records=num_records_to_populate)
        print("-" * 60)
        print(f"表格 '{table_name}' 设置完成。")
        print("-" * 60)
    except ValueError as ve:
        print(f"配置错误: {ve}")
    except sqlite3.Error as dbe:
        print(f"数据库操作失败: {dbe}")
    except Exception as ex:
        print(f"执行过程中发生未知错误: {ex}")

def main():
    """主函数，定义配置并调用设置流程。直接运行此脚本时会执行此函数。"""
    # ========================================================================
    # 用户配置区域
    # ========================================================================
    db_path_default = r"C:\Users\Administrator\AppData\Roaming\com.galgame-search.app\galgame_info.db" # <--- 修改这里
    table_name_default = "update_info"
    num_records_default = 20 # 对应 PREDEFINED_UPDATE_INFO_DATA 中的数据条数
    # ========================================================================
    
    print(f"将使用以下配置操作数据库：")
    print(f"  数据库路径: {db_path_default}")
    print(f"  表名: {table_name_default}")
    print(f"  填充记录数: {num_records_default}")
    
    print("\n警告: 直接运行 manage_update_info.py 独立填充数据时，")
    print("请确保 'galgame_info' 表已存在并且包含了此脚本将要引用的对应 ID (1-20)。")
    print("推荐通过协调脚本 (如 auto_generate_db_galgame_info.py) 来执行以保证依赖和顺序。")
    # choice = input("是否仍然要独立执行此脚本 (y/n)? ").lower().strip()
    # if choice == 'y':
    #    setup_table(table_name=table_name_default, db_path=db_path_default, num_records_to_populate=num_records_default)
    # else:
    #    print("操作已取消。")
    # 为避免意外，直接运行此脚本的 main 将只打印警告，实际操作由协调脚本进行或用户明确取消注释。
    # 如果需要直接运行，请取消上面 input 和 setup_table 调用的注释。

if __name__ == "__main__":
    print("脚本 manage_update_info.py 作为主程序执行...")
    main()
    print("脚本 manage_update_info.py 执行完毕。")