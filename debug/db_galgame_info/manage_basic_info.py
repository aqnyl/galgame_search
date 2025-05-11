#!/usr/bin/env python
# -*- coding: utf-8 -*-

"""
================================================================================
管理 'basic_info' 表格的创建与数据填充 (galgame_info.db)

文件目的：
本文件用于为 galgame_info.db 数据库自动创建 'basic_info' 表格并填充预定义的模拟数据。
遵循规范与约定进行设计，可单独执行进行调试，也可由协调脚本调用。
================================================================================
"""

import sqlite3
import os

# 预定义的 basic_info 表模拟数据列表
# 每个元组包含: (image_path)
# id 将自动生成
PREDEFINED_BASIC_INFO_DATA = [
    (r"D:\work_folder\project_code\galgame_search\resources\galgame_images_review",)
]

class BasicInfoManager:
    """
    管理 'basic_info' 表格的创建和数据填充。
    """

    def __init__(self, table_name: str, db_path: str):
        """
        初始化表格管理器。

        Args:
            table_name (str): 要操作的数据库表格的名称。
            db_path (str): SQLite 数据库文件的完整路径。
        """
        if not table_name:
            raise ValueError("Table name cannot be empty.")
        if not db_path:
            raise ValueError("Database path cannot be empty.")

        self.table_name = table_name
        self.db_path = db_path
        print(f"初始化 BasicInfoManager: 表名='{self.table_name}', 数据库路径='{self.db_path}'")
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
                raise # 目录创建失败则抛出异常

    def create_table(self):
        """
        连接到 SQLite 数据库，删除已存在的同名表格（如果存在），
        然后根据定义的模式创建新的 'basic_info' 表格。
        """
        print(f"尝试在 '{self.db_path}' 中创建表格 '{self.table_name}'...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()
                # 实现覆盖逻辑：如果表已存在则删除
                cursor.execute(f"DROP TABLE IF EXISTS \"{self.table_name}\"")
                print(f"表格 '{self.table_name}' (如果存在) 已被删除。")

                create_table_sql = f"""
                CREATE TABLE "{self.table_name}" (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    image_path TEXT NOT NULL UNIQUE
                );
                """
                cursor.execute(create_table_sql)
                print(f"表格 '{self.table_name}' 创建成功，包含字段: id, image_path。")
        except sqlite3.Error as e:
            print(f"数据库错误 (创建 basic_info 表格时): {e}")
            raise
        except Exception as e:
            print(f"发生意外错误 (创建 basic_info 表格时): {e}")
            raise

    def populate_table(self, num_records: int = 1):
        """
        向 'basic_info' 表格中填充指定数量的预定义模拟数据。

        Args:
            num_records (int): 要插入的模拟数据记录条数。默认为1。
                               将从 PREDEFINED_BASIC_INFO_DATA 列表中选取数据。
        """
        if num_records <= 0:
            print("要插入的记录数必须大于 0。")
            return

        print(f"尝试向表格 '{self.table_name}' 填充最多 {num_records} 条预定义模拟数据...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()

                insert_sql = f"""
                INSERT INTO "{self.table_name}" (image_path)
                VALUES (?);
                """

                records_to_insert = PREDEFINED_BASIC_INFO_DATA[:num_records]
                if not records_to_insert:
                    print("没有可用的预定义数据来填充表格 basic_info。")
                    return

                if num_records > len(PREDEFINED_BASIC_INFO_DATA):
                    print(f"警告: 请求插入 {num_records} 条记录到 basic_info，但只有 {len(PREDEFINED_BASIC_INFO_DATA)} 条预定义数据可用。将插入所有可用的数据。")

                records_inserted_count = 0
                for i, data_tuple in enumerate(records_to_insert):
                    try:
                        cursor.execute(insert_sql, data_tuple)
                        records_inserted_count += 1
                    except sqlite3.IntegrityError as ie:
                        print(f"  警告：插入记录到 basic_info 时发生完整性错误 (可能是 image_path '{data_tuple[0]}' 重复): {ie}。跳过此条记录。")
                    except sqlite3.Error as e:
                        print(f"  错误：插入记录 {i+1} ({data_tuple}) 到 basic_info 时发生数据库错误: {e}")
                        # 根据需要决定是否停止填充

                if records_inserted_count > 0:
                    print(f"成功向表格 '{self.table_name}' 插入了 {records_inserted_count} 条模拟数据。")
                else:
                    print(f"未能向表格 '{self.table_name}' 插入任何模拟数据。")

        except sqlite3.Error as e:
            print(f"数据库错误 (填充 basic_info 数据时): {e}")
            raise
        except Exception as e:
            print(f"发生意外错误 (填充 basic_info 数据时): {e}")
            raise

def setup_table(table_name: str, db_path: str, num_records_to_populate: int):
    """核心函数：实例化表格管理器并执行创建和填充操作。"""
    print("-" * 60)
    print(f"开始设置表格 '{table_name}' in '{db_path}'")
    print("-" * 60)
    try:
        manager = BasicInfoManager(table_name=table_name, db_path=db_path)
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
    # ** 重要 **: 请根据实际情况修改下面的 `db_path`。
    db_path_default = r"C:\Users\Administrator\AppData\Roaming\com.galgame-search.app\galgame_info.db" # <--- 修改这里
    table_name_default = "basic_info"
    num_records_default = 1
    # ========================================================================

    print(f"将使用以下配置操作数据库：")
    print(f"  数据库路径: {db_path_default}")
    print(f"  表名: {table_name_default}")
    print(f"  填充记录数: {num_records_default}")
    # choice = input("按 Enter 继续，或输入 'c' 修改配置: ").lower()
    # if choice == 'c':
    #     db_path_input = input(f"请输入数据库路径 (当前: {db_path_default}): ").strip()
    #     if db_path_input: db_path_default = db_path_input
    #     # (可以添加更多配置项的修改)

    setup_table(table_name=table_name_default, db_path=db_path_default, num_records_to_populate=num_records_default)

if __name__ == "__main__":
    print("脚本 manage_basic_info.py 作为主程序执行...")
    main()
    print("脚本 manage_basic_info.py 执行完毕。")