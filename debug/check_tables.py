import sqlite3
from prettytable import PrettyTable
import os # 用于检查文件是否存在和获取文件名

def check_sqlite_table(database_path, table_name, rows=10):
    """
    查询 SQLite 数据库的指定表，并使用 PrettyTable 格式化打印前 N 行数据。
    表头会显示字段名和字段类型。

    Args:
        database_path (str): SQLite 数据库文件的路径。
        table_name (str): 要查询的表的名称。
        rows (int): 要显示的数据行数，默认为 10。
    """
    print("-" * 60)
    # 使用 os.path.basename 获取文件名，避免打印过长路径
    db_filename = os.path.basename(database_path)
    print(f"--- Debug: 开始处理数据库 '{db_filename}' 中的表 '{table_name}' ---")

    # 检查数据库文件是否存在
    if not os.path.exists(database_path):
        print(f"--- Error: 数据库文件 '{database_path}' 不存在 ---")
        print(f"--- Debug: 表 '{table_name}' 处理完毕 ---")
        return

    conn = None  # 初始化连接变量
    try:
        # 连接到 SQLite 数据库
        conn = sqlite3.connect(database_path)
        cursor = conn.cursor()

        # 1. 检查表是否存在
        # 使用参数化查询检查表名，更安全
        cursor.execute("SELECT name FROM sqlite_master WHERE type='table' AND name=?", (table_name,))
        if not cursor.fetchone():
            print(f"--- Error: 表 '{table_name}' 在数据库 '{db_filename}' 中不存在 ---")
            # 注意：这里不需要显式调用 print debug 结束信息，finally 块会处理
            return # 直接返回

        print(f"\n=== 表: {table_name} ===")

        # 2. 获取列名和类型
        print(f"--- Debug: 正在获取 {table_name} 的列名和类型 ---")
        # PRAGMA 不支持参数化表名，但我们已在上面检查过表存在，且表名来自预定义列表，风险较低
        # 如果表名来自不可信来源，需要额外清理或验证
        cursor.execute(f"PRAGMA table_info(\"{table_name}\")") # 使用双引号包裹表名以防特殊字符
        columns_info = cursor.fetchall()
        # PRAGMA table_info 返回元组列表: (cid, name, type, notnull, dflt_value, pk)
        headers = [f"{col[1]} ({col[2].upper()})" for col in columns_info]
        print(f"--- Debug: {table_name} 的列信息: {headers} ---")

        # 3. 获取指定行数的数据
        print(f"--- Debug: 正在获取 {table_name} 的前 {rows} 行数据 ---")
        # 使用双引号包裹表名，并使用参数化查询 LIMIT 值
        query = f'SELECT * FROM "{table_name}" LIMIT ?'
        cursor.execute(query, (rows,))
        data_rows = cursor.fetchall()
        print(f"--- Debug: 为 {table_name} 获取到 {len(data_rows)} 行数据 ---")

        # 4. 使用 PrettyTable 格式化输出
        print(f"--- Debug: 正在调用 prettytable 处理 {table_name} ---")
        table = PrettyTable()
        table.field_names = headers

        if data_rows:
             # 添加数据行，将 None 转换为空字符串以便显示
            formatted_rows = [[str(item) if item is not None else '' for item in row] for row in data_rows]
            table.add_rows(formatted_rows)
        # else: # 如果没有数据，PrettyTable 会自动打印一个只有表头的空表

        # 打印表格
        print(table)
        print(f"--- Debug: prettytable 处理 {table_name} 完成 ---")

    except sqlite3.Error as e:
        # 提供更具体的错误上下文
        print(f"--- Error: 操作数据库 '{db_filename}' 表 '{table_name}' 时发生 SQLite 错误: {e} ---")
    except Exception as e:
        print(f"--- Error: 处理表 '{table_name}' 时发生意外错误: {e} ---")
    finally:
        # 无论成功或失败，最后都关闭数据库连接
        if conn:
            conn.close()
            # print(f"--- Debug: 数据库 '{db_filename}' 连接已关闭 ---") # 可选的详细调试信息
        # 总是在最后打印处理完毕信息
        print(f"--- Debug: 表 '{table_name}' 处理完毕 ---")

# --- 主程序执行部分 ---

# 定义目标数据库路径 (使用原始字符串 r"..." 处理 Windows 路径)
DB_PATH = r"C:\Users\Administrator\AppData\Roaming\com.galgame_search.app\galgame_info.db"

# 定义要检查的表格名称列表
TABLES_TO_CHECK = ["basic_info", "galgame_info", "update_info"]

print("\n" + "="*30 + f" 开始检查数据库 {os.path.basename(DB_PATH)} " + "="*30 + "\n")

# 循环遍历每个表名，并调用函数显示前10行数据
for table in TABLES_TO_CHECK:
    # 调用检查函数，默认显示10行
    check_sqlite_table(DB_PATH, table)

print("\n" + "="*30 + " 数据库检查完成 " + "="*30 + "\n")

# --- (可选) 创建示例数据库的函数，这里保留定义但不执行 ---
# def create_dummy_db(db_path='example_database.sqlite'):
#     # ... (函数内容省略) ...
#     pass
# 如果需要创建测试数据库，取消注释并调用 create_dummy_db('some_test_db.sqlite')
