#!/usr/bin/env python
# -*- coding: utf-8 -*-

"""
================================================================================
管理 'develops_table' 表格的创建与数据填充 (galgame_info.db)

文件目的：
本文件用于为 galgame_info.db 数据库自动创建 'develops_table' 表格并填充预定义的开发会社数据。
================================================================================
"""

import sqlite3
import os

# 预定义的 develops_table 表模拟数据列表
# 每条记录包含字段: develop_name
# develop_id 将自动生成
PREDEFINED_DEVELOPS_DATA = [
    ("Whirlpool",),
    ("Key",),
    ("rúf",),
    ("SAGA PLANETS",),
    ("Marmalade",),
    ("AUGUST",),
    ("Palette",),
    ("Tactics",),
    ("feng",),
    ("âge",),
    ("Lump of Sugar",),
    ("softhouse-seal",),
    ("Overflow",),
    ("其他/未知",) # 用于未明确指定或未知开发商的情况
]

class DevelopsTableManager:
    """
    管理 'develops_table' 表格的创建和数据填充。
    """
    def __init__(self, table_name: str, db_path: str):
        if not table_name:
            raise ValueError("Table name cannot be empty.")
        if not db_path:
            raise ValueError("Database path cannot be empty.")

        self.table_name = table_name
        self.db_path = db_path
        print(f"初始化 DevelopsTableManager: 表名='{self.table_name}', 数据库路径='{self.db_path}'")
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
        然后根据定义的模式创建新的 'develops_table' 表格。
        """
        print(f"尝试在 '{self.db_path}' 中创建表格 '{self.table_name}'...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()
                cursor.execute(f"DROP TABLE IF EXISTS \"{self.table_name}\"")
                print(f"表格 '{self.table_name}' (如果存在) 已被删除。")

                create_table_sql = f"""
                CREATE TABLE IF NOT EXISTS "{self.table_name}" (
                    develop_id INTEGER PRIMARY KEY AUTOINCREMENT,
                    develop_name TEXT UNIQUE NOT NULL
                );
                """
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
        向 'develops_table' 表格中填充预定义模拟数据。
        """
        records_to_insert = PREDEFINED_DEVELOPS_DATA
        if num_records > 0:
             records_to_insert = PREDEFINED_DEVELOPS_DATA[:num_records]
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
                insert_sql = f"""
                INSERT INTO "{self.table_name}" (
                    develop_name
                ) VALUES (?);
                """
                
                records_inserted_count = 0
                for i, data_tuple in enumerate(records_to_insert):
                    try:
                        cursor.execute(insert_sql, data_tuple)
                        records_inserted_count += 1
                    except sqlite3.Error as e:
                        develop_name_for_error = data_tuple[0] if len(data_tuple) > 0 else "N/A"
                        print(f"  错误：插入记录 {i+1} (开发商名称: {develop_name_for_error}) 到 {self.table_name} 时发生数据库错误: {e}")
                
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
        manager = DevelopsTableManager(table_name=table_name, db_path=db_path)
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
    table_name_default = "develops_table"
    num_records_default = len(PREDEFINED_DEVELOPS_DATA) # 插入所有预定义数据

    print(f"将使用以下配置操作数据库：")
    print(f"  数据库路径: {db_path_default}")
    print(f"  表名: {table_name_default}")
    print(f"  填充记录数: {num_records_default}")

    setup_table(table_name=table_name_default, db_path=db_path_default, num_records_to_populate=num_records_default)

if __name__ == "__main__":
    print("脚本 manage_develops_table.py 作为主程序执行...")
    main()
    print("脚本 manage_develops_table.py 执行完毕。")