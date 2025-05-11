#!/usr/bin/env python
# -*- coding: utf-8 -*-

"""
================================================================================
管理 'galgame_info' 表格的创建与数据填充 (galgame_info.db)

文件目的：
本文件用于为 galgame_info.db 数据库自动创建 'galgame_info' 表格并填充预定义的模拟数据。
包含新增的 develop_id 字段。
遵循规范与约定进行设计，可单独执行进行调试，也可由协调脚本调用。
================================================================================
"""

import sqlite3
import os

# 预定义的 galgame_info 表模拟数据列表 (20条记录)
# 每条记录包含字段:
# 大小, 生肉, 压缩大小, 上传时间, 密码, 存储名称, 补充说明, 特殊标签,
# image_name, image_url, img_url_preview, 游戏名称, 压缩格式, develop_id
# id 将自动生成
# develop_id 对应 'develops_table' 中的 ID:
# 1: Whirlpool, 2: Key, 3: rúf, 4: SAGA PLANETS, 5: Marmalade, 6: AUGUST, 7: Palette,
# 8: Tactics, 9: feng, 10: âge, 11: Lump of Sugar, 12: softhouse-seal, 13: Overflow, 14: 其他/未知
PREDEFINED_GALGAME_INFO_DATA = [
    (1939452974, None, 1427057991, "2024-11-06 00:27:58", "38eiheiheio", "44-xgal", None, None, "44-xgal.webp", "https://i.postimg.cc/7hDscPvv/44-xgal.png", "https://i.postimg.cc/MTJtSnJP/44-xgal.webp", "妹调教日记本篇汉化", None, 9),
    (2526921479, None, 2228258010, "2024-10-06 23:55:21", "38eiheiheio", "2-xgal", None, None, "2-xgal.webp", "https://i.postimg.cc/pdDZKN7p/2-xgal.png", "https://i.postimg.cc/qM2JJYK1/2-xgal.webp", "ever17", None, 2),
    (1865245112, None, 1160057741, "2024-07-07 00:22:46", "38eiheiheio", "345-xgal", None, None, "345-xgal.webp", "https://i.postimg.cc/JhV0b2DF/345-xgal.png", "https://i.postimg.cc/rmSjFx10/345-xgal.webp", "猫忍之心1", None, 1),
    (1699504953, None, 1459546875, "2024-07-07 00:22:46", "38eiheiheio", "346-xgal", None, None, "346-xgal.webp", "https://i.postimg.cc/Vv6kfypJ/346-xgal.png", "https://i.postimg.cc/mkjS746T/346-xgal.webp", "猫忍之心2", None, 1),
    (1369275364, None, 1183172116, "2024-07-07 00:22:46", "38eiheiheio", "347-xgal", None, None, "347-xgal.webp", "https://i.postimg.cc/pX3LH6Zd/347-xgal.png", "https://i.postimg.cc/44QPDv4j/347-xgal.webp", "猫忍之心2Love+PLUS", None, 1),
    (1898449270, None, 1574029067, "2024-07-07 00:22:46", "38eiheiheio", "348-xgal", None, None, "348-xgal.webp", "https://i.postimg.cc/BnDQQBYB/348-xgal.png", "https://i.postimg.cc/Gh3KdBHt/348-xgal.webp", "猫忍之心3", None, 1),
    (907466317, None, 687410634, "2024-07-07 00:22:46", "38eiheiheio", "349-xgal", None, None, "349-xgal.webp", "https://i.postimg.cc/k4Mns3nT/349-xgal.png", "https://i.postimg.cc/Wb9n32kn/349-xgal.webp", "猫忍之心Plus Nachi", None, 1),
    (1078501722, None, 858291530, "2024-07-07 00:22:46", "38eiheiheio", "350-xgal", None, None, "350-xgal.webp", "https://i.postimg.cc/hG1DVPqJ/350-xgal.png", "https://i.postimg.cc/nhC196Kt/350-xgal.webp", "猫忍之心Plus Saiha", None, 1),
    (4081553605, None, 3366274972, "2024-07-07 00:22:46", "38eiheiheio", "351-xgal", None, None, "351-xgal.webp", "https://i.postimg.cc/j58Rkg2t/351-xgal.png", "https://i.postimg.cc/DzGdBLYj/351-xgal.webp", "献给神明般的你", None, 4),
    (2003219605, None, 1470229397, "2024-11-06 14:10:05", "38eiheiheio", "53-xgal", None, None, "53-xgal.webp", "https://i.postimg.cc/pdCp8q2D/53-xgal.png", "https://i.postimg.cc/xCm7Grn7/24-xgal.webp", "堕姫", None, 3),
    (3707770598, None, 3211976454, "2024-11-06 09:53:21", "38eiheiheio", "164-xgal", None, None, "164-xgal.webp", "https://i.postimg.cc/bNNcGH6j/164-xgal.png", "https://i.postimg.cc/GpwSc7kx/164-xgal.webp", "辉光翼战记", None, 10),
    (3308456307, None, 2899791266, "2024-11-06 01:28:00", "38eiheiheio", "130-xgal", None, None, "130-xgal.webp", "https://i.postimg.cc/02NdKbD4/130-xgal.png", "https://i.postimg.cc/nrGnk9p6/130-xgal.webp", "糖调", None, 5),
    (4118641114, None, 3526470710, "2024-11-06 11:57:52", "38eiheiheio", "245-xgal", None, None, "245-xgal.webp", "https://i.postimg.cc/43dtSMNx/245-xgal.png", "https://i.postimg.cc/sDnBSxKM/245-xgal.webp", "冥契的牧神节", None, 6),
    (4298582900, None, 3736174874, "2024-07-07 00:22:46", "38eiheiheio", "266-xgal", None, None, "266-xgal.webp", "https://i.postimg.cc/cJgCYNLw/266-xgal.png", "https://i.postimg.cc/nrSHsjZZ/266-xgal.webp", "9-nine-Episode 4-雪色雪花雪之痕", None, 7),
    (6298498045, None, 6114325903, "2024-07-07 00:22:46", "38eiheiheio", "278-xgal", None, None, "278-xgal.webp", "https://i.postimg.cc/43bMWYyg/278-xgal.png", "https://i.postimg.cc/3rf7FG5Q/278-xgal.webp", "ONE", None, 8),
    (7431687494, None, 4904518713, "2024-07-07 00:22:46", "38eiheiheio", "279-xgal", None, None, "279-xgal.webp", "https://i.postimg.cc/QCMR9jXr/279-xgal.png", "https://i.postimg.cc/ZnnmhbNQ/279-xgal.webp", "PRIMAL×HEARTS", None, 11),
    (7211025651, None, 4990300085, "2024-07-07 00:22:46", "38eiheiheio", "280-xgal", None, None, "280-xgal.webp", "https://i.postimg.cc/zGh4Rt13/280-xgal.png", "https://i.postimg.cc/c4KW9J0g/280-xgal.webp", "PRIMAL×HEARTS2", None, 11),
    (7829084194, None, 5456282251, "2024-07-07 00:22:46", "38eiheiheio", "281-xgal", None, None, "281-xgal.webp", "https://i.postimg.cc/9FRnv801/281-xgal.png", "https://i.postimg.cc/HsfgfCkS/281-xgal.webp", "Rewrite", None, 2),
    (712843312, None, 505385593, "2024-07-07 00:22:46", "38eiheiheio", "282-xgal", None, None, "282-xgal.webp", "https://i.postimg.cc/NG7wb8p5/282-xgal.png", "https://i.postimg.cc/YCYH7y4t/282-xgal.webp", "saimin_kasumi", None, 12),
    (18898391151, None, 16732637767, "2024-07-07 00:22:46", "38eiheiheio", "283-xgal", None, None, "283-xgal.webp", "https://i.postimg.cc/43Tqv6JP/283-xgal.png", "https://i.postimg.cc/SK4px78C/283-xgal.webp", "SHINY DAYS （シャイニーサマーデイズ）", None, 13)
]

class GalgameInfoManager:
    """
    管理 'galgame_info' 表格的创建和数据填充。
    """
    def __init__(self, table_name: str, db_path: str):
        if not table_name:
            raise ValueError("Table name cannot be empty.")
        if not db_path:
            raise ValueError("Database path cannot be empty.")

        self.table_name = table_name
        self.db_path = db_path
        print(f"初始化 GalgameInfoManager: 表名='{self.table_name}', 数据库路径='{self.db_path}'")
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
        然后根据定义的模式创建新的 'galgame_info' 表格。
        """
        print(f"尝试在 '{self.db_path}' 中创建表格 '{self.table_name}'...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()
                # 启用外键约束，如果需要在表级别强制执行
                # cursor.execute("PRAGMA foreign_keys = ON;")
                cursor.execute(f"DROP TABLE IF EXISTS \"{self.table_name}\"")
                print(f"表格 '{self.table_name}' (如果存在) 已被删除。")

                create_table_sql = f"""
                CREATE TABLE IF NOT EXISTS "{self.table_name}" (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    "大小" INTEGER,
                    "生肉" INTEGER,
                    "压缩大小" INTEGER,
                    "上传时间" TEXT,
                    "密码" TEXT,
                    "存储名称" TEXT,
                    "补充说明" TEXT,
                    "特殊标签" TEXT,
                    image_name TEXT,
                    image_url TEXT,
                    img_url_preview TEXT,
                    "游戏名称" TEXT,
                    "压缩格式" TEXT,
                    develop_id INTEGER, 
                    FOREIGN KEY (develop_id) REFERENCES develops_table(develop_id) 
                        ON DELETE SET NULL ON UPDATE CASCADE 
                );
                """
                # 注意：FOREIGN KEY 的 ON DELETE, ON UPDATE 行为可以根据需求调整
                # ON DELETE SET NULL: 如果关联的 develops_table 记录被删除，galgame_info 中的 develop_id 会设为 NULL
                # ON UPDATE CASCADE: 如果关联的 develops_table 记录的 develop_id 更新，galgame_info 中的 develop_id 也会级联更新
                cursor.execute(create_table_sql)
                print(f"表格 '{self.table_name}' 创建成功。")
        except sqlite3.Error as e:
            print(f"数据库错误 (创建 {self.table_name} 表格时): {e}")
            raise
        except Exception as e:
            print(f"发生意外错误 (创建 {self.table_name} 表格时): {e}")
            raise

    def populate_table(self, num_records: int = 20):
        """
        向 'galgame_info' 表格中填充预定义模拟数据。ID 将自动生成。
        """
        if num_records <= 0:
            print(f"要插入的记录数必须大于 0 (请求 {num_records} 条)。将插入所有预定义数据。")
            records_to_insert = PREDEFINED_GALGAME_INFO_DATA
        else:
            records_to_insert = PREDEFINED_GALGAME_INFO_DATA[:num_records]


        print(f"尝试向表格 '{self.table_name}' 填充最多 {len(records_to_insert)} 条预定义模拟数据...")
        try:
            with sqlite3.connect(self.db_path) as conn:
                cursor = conn.cursor()
                # 再次启用外键约束，确保插入时检查
                # cursor.execute("PRAGMA foreign_keys = ON;")
                insert_sql = f"""
                INSERT INTO "{self.table_name}" (
                    "大小", "生肉", "压缩大小", "上传时间", "密码", "存储名称", 
                    "补充说明", "特殊标签", image_name, image_url, 
                    img_url_preview, "游戏名称", "压缩格式", develop_id
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?);
                """
                if not records_to_insert:
                    print(f"没有可用的预定义数据来填充表格 {self.table_name}。")
                    return
                
                if num_records > 0 and num_records > len(PREDEFINED_GALGAME_INFO_DATA):
                    print(f"警告: 请求插入 {num_records} 条记录到 {self.table_name}，但只有 {len(PREDEFINED_GALGAME_INFO_DATA)} 条预定义数据可用。将插入所有可用的数据。")

                records_inserted_count = 0
                for i, data_tuple in enumerate(records_to_insert):
                    try:
                        cursor.execute(insert_sql, data_tuple)
                        records_inserted_count += 1
                    except sqlite3.Error as e:
                        game_name_for_error = data_tuple[11] if len(data_tuple) > 11 else "N/A"
                        print(f"  错误：插入记录 {i+1} (游戏名称: {game_name_for_error}) 到 {self.table_name} 时发生数据库错误: {e}")
                        print(f"  问题数据: {data_tuple}")
                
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
        manager = GalgameInfoManager(table_name=table_name, db_path=db_path)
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
    db_path_default = r"C:\Users\Administrator\AppData\Roaming\com.galgame-search.app\galgame_info.db" # <--- 修改这里
    table_name_default = "galgame_info"
    num_records_default = 20 # 对应 PREDEFINED_GALGAME_INFO_DATA 中的数据条数

    print(f"将使用以下配置操作数据库：")
    print(f"  数据库路径: {db_path_default}")
    print(f"  表名: {table_name_default}")
    print(f"  填充记录数: {num_records_default}")

    # 注意：此脚本单独运行时，依赖的 develops_table 可能不存在或为空。
    # 推荐通过 auto_generate_db_galgame_info.py 运行以确保依赖关系。
    print("警告：单独运行此脚本可能因外键约束 (develop_id) 导致错误，除非依赖表已存在且包含所需数据。")
    print("建议通过主协调脚本 (auto_generate_db_galgame_info.py) 执行。")

    setup_table(table_name=table_name_default, db_path=db_path_default, num_records_to_populate=num_records_default)

if __name__ == "__main__":
    print("脚本 manage_galgame_info.py 作为主程序执行...")
    main()
    print("脚本 manage_galgame_info.py 执行完毕。")