#!/usr/bin/env python
# -*- coding: utf-8 -*-

"""
================================================================================
数据库自动化设置协调脚本 (auto_generate_db_galgame_info.py)

文件目的：
本文件作为主入口脚本，用于组织和执行多个表格管理脚本，
以在 SQLite 数据库 (galgame_info.db) 中按顺序创建和填充多个表格。
如果数据库文件已存在，将提示用户是否删除并重建。

如何使用：
1. 确保 `manage_basic_info.py`, `manage_galgame_info.py`, `manage_update_info.py`,
   `manage_develops_table.py`, `manage_tag_table.py`, `manage_game_tag_table.py`
   与此脚本位于同一目录。
2. 根据需要检查并修改 `DB_PATH` 和 `TABLES_CONFIG` 中的配置。
3. 直接运行此 Python 脚本 (`python auto_generate_db_galgame_info.py`)
   来启动数据库设置过程。
================================================================================
"""

import sqlite3
import os
import sys
import traceback # 用于在发生未知错误时打印详细堆栈信息

# --- 导入各个表的管理器类 ---
try:
    from manage_basic_info import BasicInfoManager
    from manage_galgame_info import GalgameInfoManager # 更新后的
    from manage_update_info import UpdateInfoManager
    from manage_develops_table import DevelopsTableManager # 新增
    from manage_tag_table import TagTableManager       # 新增
    from manage_game_tag_table import GameTagTableManager # 新增
    print("所有表管理模块导入成功。")
except ImportError as e:
    print(f"错误：无法导入所需的表管理模块: {e}", file=sys.stderr)
    print("请确保 manage_basic_info.py, manage_galgame_info.py, manage_update_info.py, "
          "manage_develops_table.py, manage_tag_table.py, 和 manage_game_tag_table.py 文件", file=sys.stderr)
    print("与此脚本 (auto_generate_db_galgame_info.py) 在同一目录下。", file=sys.stderr)
    sys.exit(1)

# --- 用户配置 ---

# ** 重要 **: 这是您的 SQLite 数据库文件的**完整路径**。
DB_PATH = r"C:\Users\Administrator\AppData\Roaming\com.galgame-search.app\galgame_info.db" # <--- 请确认此路径

# ** 重要 **: 配置要创建和填充的表格列表。
# 'name': 数据库中的表名。
# 'manager': 对应此表的管理类。
# 'populate_records': 要生成的模拟数据记录数。
#                      -1 表示使用管理器中定义的所有预定义数据。
#                      0 表示不填充数据（但仍创建表）。
#                      >0 表示填充指定数量的记录。
# ** 顺序至关重要 **:
# 1. develops_table: 独立表，被 galgame_info 引用。
# 2. tag_table: 独立表，被 game_tag_table 引用。
# 3. basic_info: 独立表。
# 4. galgame_info: 主表，引用 develops_table, 被 update_info 和 game_tag_table 引用。其 ID (自动生成为 1-20) 会被引用。
# 5. game_tag_table: 依赖于 galgame_info 和 tag_table。
# 6. update_info: 依赖于 galgame_info 表中已存在的 ID (1-20)。
TABLES_CONFIG = [
    {
        'name': 'develops_table',
        'manager': DevelopsTableManager,
        'populate_records': -1 # 使用 DevelopsTableManager 中定义的所有预定义数据
    },
    {
        'name': 'tag_table',
        'manager': TagTableManager,
        'populate_records': -1 # 使用 TagTableManager 中定义的所有预定义数据
    },
    {
        'name': 'basic_info',
        'manager': BasicInfoManager,
        'populate_records': 1   # PREDEFINED_BASIC_INFO_DATA 中的数据条数
    },
    {
        'name': 'galgame_info',
        'manager': GalgameInfoManager,
        'populate_records': 20 # PREDEFINED_GALGAME_INFO_DATA 中的数据条数
    },
    {
        'name': 'game_tag_table',
        'manager': GameTagTableManager,
        'populate_records': -1 # 使用 GameTagTableManager 中定义的所有预定义数据
    },
    {
        'name': 'update_info',
        'manager': UpdateInfoManager,
        'populate_records': 20 # PREDEFINED_UPDATE_INFO_DATA 中的数据条数
    },
]

# --- 脚本主逻辑 ---

def main_orchestrator(): # 重命名以避免与单个管理脚本中的 main 混淆
    """执行数据库创建和所有表的初始化流程。"""
    print("=" * 70)
    print("开始执行数据库自动化设置协调脚本 (galgame_info.db)")
    print(f"目标数据库文件: {DB_PATH}")
    print("=" * 70)

    if not TABLES_CONFIG:
        print("错误：`TABLES_CONFIG` 为空。请在脚本中配置要处理的表格。", file=sys.stderr)
        return

    db_dir = os.path.dirname(DB_PATH)

    # 1. 确保数据库文件所在的目录存在
    if db_dir and not os.path.exists(db_dir):
        print(f"数据库目录 '{db_dir}' 不存在，正在创建...")
        try:
            os.makedirs(db_dir, exist_ok=True)
            print(f"目录 '{db_dir}' 创建（或已存在）成功。")
        except OSError as e:
            print(f"错误：无法创建目录 '{db_dir}': {e}", file=sys.stderr)
            return # 目录创建失败则无法继续

    # 2. 检查数据库文件是否存在，并根据用户选择处理
    if os.path.exists(DB_PATH):
        while True:
            choice = input(f"警告：数据库文件 '{DB_PATH}' 已存在。\n"
                           "是否要删除此文件并重新创建所有表格和数据？\n"
                           "输入 'y' 删除并继续，输入 'n' 退出脚本。(y/n): ").lower().strip()
            if choice == 'y':
                print(f"正在尝试删除旧的数据库文件: '{DB_PATH}'...")
                try:
                    # 尝试关闭可能存在的连接
                    try:
                        conn_check = sqlite3.connect(DB_PATH)
                        # 在删除前确保所有连接已关闭，特别是如果其他脚本或工具可能持有连接
                        # 对于 PRAGMA foreign_keys=ON，它通常是每个连接的设置。
                        # 如果这里要确保外键在删除/创建时被正确处理，
                        # 最好是在各个 manager 的 connect() 中处理。
                        # sqlite3.Connection.close() 会隐式地回滚任何未提交的事务。
                        conn_check.close()
                    except sqlite3.Error:
                        pass # 如果连接本身就打不开或已关闭，忽略

                    os.remove(DB_PATH)
                    print(f"已成功删除旧的数据库文件。")
                except OSError as e:
                    print(f"错误：无法删除旧数据库文件 '{DB_PATH}': {e}", file=sys.stderr)
                    print("请检查文件权限或是否有其他程序正在使用该文件 (如 SQLite Browser)。", file=sys.stderr)
                    print("脚本将终止。")
                    return # 删除失败则终止
                except Exception as e_generic:
                    print(f"删除文件 '{DB_PATH}' 时发生意外错误: {e_generic}", file=sys.stderr)
                    return
                break # 用户确认删除，跳出循环
            elif choice == 'n':
                print("操作已取消。脚本将终止，保留现有数据库文件。")
                return # 用户选择不删除，终止脚本
            else:
                print("无效输入，请输入 'y' 或 'n'。")
    else:
        print(f"数据库文件 '{DB_PATH}' 不存在，将创建新的数据库。")

    # 在所有操作开始前，可以考虑为整个过程建立一个连接并开启外键支持
    # 但由于每个 manager 独立管理自己的连接，这里不作全局设置
    # conn_main = None
    # try:
    #     conn_main = sqlite3.connect(DB_PATH)
    #     cursor_main = conn_main.cursor()
    #     cursor_main.execute("PRAGMA foreign_keys = ON;") # 为此连接启用外键
    #     conn_main.commit() # 确保 PRAGMA 设置生效
    #     print("已为数据库连接启用外键约束 (PRAGMA foreign_keys = ON)。")
    # except sqlite3.Error as e:
    #     print(f"警告：无法为数据库连接启用外键约束: {e}", file=sys.stderr)
    # finally:
    #     if conn_main:
    #         conn_main.close()

    # 用于存储可能需要在表之间传递的动态生成 ID 的字典 (模板保留，此特定场景不使用其传递功能)
    # generated_ids = {}

    # 3. 依次创建和填充所有表格
    print("\n--- 开始按顺序创建和填充表格 ---")
    all_successful = True
    for config in TABLES_CONFIG:
        table_name = config.get('name')
        manager_class = config.get('manager')
        num_records_to_populate = config.get('populate_records', 0) # 默认为 0

        if not table_name or not manager_class:
            print(f"错误：表格配置不完整，缺少 'name' 或 'manager': {config}", file=sys.stderr)
            all_successful = False
            break # 配置错误，停止

        print(f"\n处理表格: '{table_name}'...")
        try:
            # 实例化对应表格的管理器
            manager = manager_class(table_name=table_name, db_path=DB_PATH)

            # 创建表格 (每个管理器的 create_table 内部会 DROP TABLE IF EXISTS)
            print(f"  [1/2] 调用 '{manager_class.__name__}.create_table()'...")
            manager.create_table()
            print(f"  表格 '{table_name}' 创建（或已覆盖）成功。")

            # 填充数据
            print(f"  [2/2] 调用 '{manager_class.__name__}.populate_table()'...")
            
            # 检查 populate_table 是否接受 num_records 参数
            # populate_table 的参数签名在各个管理器中可能不同
            # 有些可能只接受 num_records，有些可能不接受（如果数据是固定的）
            # 这里的逻辑简化为：如果 populate_records >= 0，则传递它，否则不传递（让管理器使用其默认行为）
            
            # hasattr(manager, 'populate_table') 确保方法存在
            if hasattr(manager, 'populate_table'):
                import inspect
                sig = inspect.signature(manager.populate_table)
                
                if 'num_records' in sig.parameters:
                    if num_records_to_populate >= 0: # 包括0，允许填充0条记录
                        manager.populate_table(num_records=num_records_to_populate)
                        print(f"  表格 '{table_name}' 数据填充尝试完成 ({num_records_to_populate} 条记录请求)。")
                    else: # num_records_to_populate == -1 (或其他负数)，表示使用管理器内部默认
                        manager.populate_table() # 调用不带 num_records 的版本
                        print(f"  表格 '{table_name}' 数据填充尝试完成 (使用管理器默认记录数)。")
                else: # populate_table 不接受 num_records 参数
                    manager.populate_table()
                    print(f"  表格 '{table_name}' 静态数据填充尝试完成。")
            else:
                print(f"  警告：管理器 '{manager_class.__name__}' 没有 'populate_table' 方法。跳过数据填充。")
            
            print(f"表格 '{table_name}' 处理成功。")

        except ValueError as ve:
            print(f"错误 (配置或参数问题): 处理表格 '{table_name}' 失败: {ve}", file=sys.stderr)
            traceback.print_exc()
            all_successful = False; break
        except sqlite3.Error as dbe:
            print(f"数据库错误: 处理表格 '{table_name}' 失败: {dbe}", file=sys.stderr)
            traceback.print_exc()
            all_successful = False; break
        except AttributeError as ae:
            print(f"错误 (方法不存在?): 处理表格 '{table_name}' 失败: {ae}", file=sys.stderr)
            print(f"  请确保类 '{manager_class.__name__}' 实现了预期的方法 (如 'create_table', 'populate_table')。", file=sys.stderr)
            traceback.print_exc()
            all_successful = False; break
        except Exception as ex:
            print(f"未知错误: 处理表格 '{table_name}' 失败: {ex}", file=sys.stderr)
            traceback.print_exc()
            all_successful = False; break

    # 4. 完成报告
    print("\n" + "=" * 70)
    if all_successful:
        print("所有配置的表格均已成功处理！")
        print(f"数据库 '{DB_PATH}' 初始化/更新完成。")
        print("建议使用 SQLite Browser 等工具检查数据库内容和结构。")
        print("注意：如果表格间存在外键约束，请确保它们的创建和填充顺序正确，且引用的数据存在。")
    else:
        print("数据库初始化过程中遇到错误。部分表格可能未成功处理或处理不完整。")
        print("请检查上面的错误信息。")
    print("=" * 70)

if __name__ == "__main__":
    # 确保至少有一个表格被配置
    if not TABLES_CONFIG:
        print("错误：在 `TABLES_CONFIG` 列表中没有配置任何表格。", file=sys.stderr)
        print("请编辑此脚本并添加至少一个表格的配置信息。", file=sys.stderr)
    else:
        main_orchestrator()