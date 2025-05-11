#!/usr/bin/env python
# -*- coding: utf-8 -*-

"""
================================================================================
管理 'game_tag_table' 表格的创建与数据填充 (galgame_info.db)

文件目的：
本文件用于为 galgame_info.db 数据库自动创建 'game_tag_table' 表格
并将预定义的 galgame_info 记录与 tag_table 记录关联起来。
================================================================================
"""

import sqlite3
import os

# 预定义的 game_tag_table 关联数据列表
# 每条记录包含字段: (game_id, tag_id)
# game_id 对应 galgame_info 表中的 id (通常是 1-20)
# tag_id 对应 tag_table 表中的 id (例如: 1='r18', 2='全年龄', 3='通关')
PREDEFINED_GAME_TAG_DATA = [
    # 猫忍之心系列 (IDs 3-8) - r18 (tag_id 1)
    (3, 1), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1),
    # 堕姫 (ID 10) - r18 (tag_id 1), 通关 (tag_id 3)
    (10, 1), (10, 3),
    # Rewrite (ID 18) - 全年龄 (tag_id 2)
    (18, 2),
    # 妹调教日记本篇汉化 (ID 1) - r18 (tag_id 1), 汉化 (tag_id 4)
    (1, 1), (1, 4),
    # 献给神明般的你 (ID 9) - r18 (tag_id 1), ADV (tag_id 5)
    (9, 1), (9, 5),
    # ever17 (ID 2) - 全年龄 (tag_id 2), ADV (tag_id 5)
    (2, 2), (2, 5),
]

class GameTagTableManager:
    """
    管理 'game_tag_table' 表格的创建和数据填充。
    """
    def __init__(self, table_name: str, db_path: str):
        if not table_name:
            raise ValueError("Table name cannot be empty.")
        if not db_path:
            raise ValueError("Database path cannot be empty.")

        self.table_name = table_name
        self.db_path = db_path
        print(f"初始化 GameTagTableManager: 表名='{self.table_name}', 数据库路径='{self.db_path}'")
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
        然后根据定义的模式创建新的 'game_tag_table' 表格。
        """
        print(f"尝试在 '{self.db_path}' 中创建表格 '{self.table_name}'...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()
                # cursor.execute("PRAGMA foreign_keys = ON;") # 确保外键约束有效
                cursor.execute(f"DROP TABLE IF EXISTS \"{self.table_name}\"")
                print(f"表格 '{self.table_name}' (如果存在) 已被删除。")

                create_table_sql = f"""
                CREATE TABLE IF NOT EXISTS "{self.table_name}" (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    game_id INTEGER NOT NULL,
                    tag_id INTEGER NOT NULL,
                    FOREIGN KEY (game_id) REFERENCES galgame_info(id) 
                        ON DELETE CASCADE ON UPDATE CASCADE,
                    FOREIGN KEY (tag_id) REFERENCES tag_table(tag_id) 
                        ON DELETE CASCADE ON UPDATE CASCADE,
                    UNIQUE (game_id, tag_id)
                );
                """
                # ON DELETE CASCADE: 如果关联的 galgame_info 或 tag_table 记录被删除，此关联记录也会被删除
                # ON UPDATE CASCADE: 如果关联的 galgame_info 或 tag_table 记录的 ID 更新，此关联记录中的 ID 也会级联更新
                cursor.execute(create_table_sql)
                print(f"表格 '{self.table_name}' 创建成功。")
        except sqlite3.Error as e:
            print(f"数据库错误 (创建 {self.table_name} 表格时): {e}")
            raise
        except Exception as e:
            print(f"发生意外错误 (创建 {self.table_name} 表格时): {e}")
            raise

    def populate_table(self, num_records: int = -1): # num_records -1 表示插入所有预定义数据
        """
        向 'game_tag_table' 表格中填充预定义模拟数据。
        """
        records_to_insert = PREDEFINED_GAME_TAG_DATA
        if num_records > 0:
            records_to_insert = PREDEFINED_GAME_TAG_DATA[:num_records]
        elif num_records == 0:
            print(f"请求插入 0 条记录到 {self.table_name}，不执行任何操作。")
            return

        if not records_to_insert:
            print(f"没有可用的预定义数据来填充表格 {self.table_name}。")
            return

        print(f"尝试向表格 '{self.table_name}' 填充 {len(records_to_insert)} 条预定义模拟数据...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()
                # cursor.execute("PRAGMA foreign_keys = ON;") # 确保外键约束有效
                insert_sql = f"""
                INSERT INTO "{self.table_name}" (
                    game_id, tag_id
                ) VALUES (?, ?);
                """
                
                records_inserted_count = 0
                for i, data_tuple in enumerate(records_to_insert):
                    try:
                        cursor.execute(insert_sql, data_tuple)
                        records_inserted_count += 1
                    except sqlite3.Error as e:
                        print(f"  错误：插入记录 {i+1} (game_id: {data_tuple[0]}, tag_id: {data_tuple[1]}) 到 {self.table_name} 时发生数据库错误: {e}")
                
                if records_inserted_count > 0:
                    print(f"成功向表格 '{self.table_name}' 插入了 {records_inserted_count} 条模拟数据。")
                else:
                    print(f"未能向表格 '{self.table_name}' 插入任何模拟数据。")
        except sqlite3.Error as e:
            print(f"数据库错误 (填充 {self.table_name} 数据时): {e}")
            raise
        except Exception as e:
            print(f"发生意外错误 (填充 {self.table_name} 数据时): {e}")
            raise

def setup_table(table_name: str, db_path: str, num_records_to_populate: int):
    """核心函数：实例化表格管理器并执行创建和填充操作。"""
    print("-" * 60)
    print(f"开始设置表格 '{table_name}' in '{db_path}'")
    print("-" * 60)
    try:
        manager = GameTagTableManager(table_name=table_name, db_path=db_path)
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
    db_path_default = r"C:\Users\Administrator\AppData\Roaming\com.galgame-search.app\galgame_info.db" # <--- 检查此路径
    table_name_default = "game_tag_table"
    num_records_default = len(PREDEFINED_GAME_TAG_DATA) # 插入所有预定义数据

    print(f"将使用以下配置操作数据库：")
    print(f"  数据库路径: {db_path_default}")
    print(f"  表名: {table_name_default}")
    print(f"  填充记录数: {num_records_default}")
    
    print("警告：单独运行此脚本可能因外键约束 (game_id, tag_id) 导致错误，除非依赖表 (galgame_info, tag_table) 已存在且包含所需数据。")
    print("建议通过主协调脚本 (auto_generate_db_galgame_info.py) 执行。")

    setup_table(table_name=table_name_default, db_path=db_path_default, num_records_to_populate=num_records_default)

if __name__ == "__main__":
    print("脚本 manage_game_tag_table.py 作为主程序执行...")
    main()
    print("脚本 manage_game_tag_table.py 执行完毕。")