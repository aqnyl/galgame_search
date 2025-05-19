import sqlite3
import sys

def main():
    db_path = input("请输入SQLite数据库文件的路径: ")

    try:
        conn = sqlite3.connect(db_path)
        cursor = conn.cursor()

        # 获取所有表格名称
        cursor.execute("SELECT name FROM sqlite_master WHERE type='table';")
        tables = cursor.fetchall()

        if not tables:
            print(f"数据库 '{db_path}' 中没有找到任何表格。")
            return

        print("\n找到以下表格:")
        for table in tables:
            table_name = table[0]
            print(f"- {table_name}")

        print("\n--- 表格信息 ---")

        for table in tables:
            table_name = table[0]
            print(f"\n表格: {table_name}")

            # 获取表格结构
            print("  结构:")
            cursor.execute(f"PRAGMA table_info({table_name});")
            schema_info = cursor.fetchall()
            for col_info in schema_info:
                print(f"    列名: {col_info[1]}, 类型: {col_info[2]}, 可否为空: {"YES" if col_info[3] else "NO"}, 默认值: {col_info[4]}, 主键: {"YES" if col_info[5] else "NO"}")

            # 获取前5行数据
            print("  前5行数据:")
            try:
                cursor.execute(f"SELECT * FROM {table_name} LIMIT 5;")
                rows = cursor.fetchall()
                if rows:
                    # 打印列头
                    col_names = [description[0] for description in cursor.description]
                    print("    " + " | ".join(col_names))
                    print("    " + "---" * len(col_names))
                    for row in rows:
                        print("    " + " | ".join(map(str, row)))
                else:
                    print("    (表格为空)")
            except Exception as data_err:
                print(f"    无法读取数据: {data_err}")

        conn.close()

    except FileNotFoundError:
        print(f"错误: 未找到文件 '{db_path}'。请检查路径是否正确。")
    except sqlite3.Error as e:
        print(f"数据库错误: {e}")
    except Exception as e:
        print(f"发生未知错误: {e}")

if __name__ == "__main__":
    main()
