mod plc;
mod sqlserver;

use anyhow::Result;
use plc::{PlcConfig, PlcManager};
use sqlserver::{SqlServerConfig, SqlServerManager};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    // println!("=== 如皋MES项目 - PLC连接示例 ===\n");

    // // 创建PLC配置
    // // 根据实际情况修改IP地址、Rack和Slot
    // let config = PlcConfig::new("169.254.213.138", 0, 1);

    // // 创建PLC管理器
    // let plc = PlcManager::new(config.clone())?;

    // // 连接到PLC
    // plc.connect()?;

    // // 检查连接状态
    // if plc.is_connected() {
    //     println!("PLC连接状态: 已连接\n");

    //     // === 示例1: 读写Bool值 ===
    //     println!("=== 示例1: 读写Bool值 ===");

    //     // 测试写入性能
    //     let start = Instant::now();
    //     match plc.write_bool(3, 12, 0, false) {
    //         Ok(_) => {
    //             let duration = start.elapsed();
    //             println!("写入Bool值 DB3.DBX12.0 = false 成功");
    //             println!("写入耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("写入Bool失败: {}", e),
    //     }

    //     // 测试读取性能
    //     let start = Instant::now();
    //     match plc.read_bool(3, 12, 0) {
    //         Ok(value) => {
    //             let duration = start.elapsed();
    //             println!("读取Bool值 DB3.DBX12.0: {}", value);
    //             println!("读取耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("读取Bool失败: {}", e),
    //     }
    //     println!();

    //     // // === 示例2: 读写整数值 ===
    //     println!("=== 示例2: 读写整数值 ===");

    //     // 测试读取Word性能
    //     let start = Instant::now();
    //     match plc.read_word(3, 276) {
    //         Ok(value) => {
    //             let duration = start.elapsed();
    //             println!("读取Word值 DB3.DBW276: {}", value);
    //             println!("读取耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("读取Word失败: {}", e),
    //     }

    //     // 测试写入Word性能
    //     let start = Instant::now();
    //     match plc.write_word(3, 276, 1234) {
    //         Ok(_) => {
    //             let duration = start.elapsed();
    //             println!("写入Word值 DB3.DBW276 = 1234 成功");
    //             println!("写入耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("写入Word失败: {}", e),
    //     }
    //     println!();

    //     // // 读取 DB1.DBD4 (DInt类型)
    //     // match plc.read_dint(1, 4) {
    //     //     Ok(value) => println!("读取DInt值 DB1.DBD4: {}", value),
    //     //     Err(e) => println!("读取DInt失败: {}", e),
    //     // }

    //     // // 写入 DB1.DBD4 = 123456
    //     // match plc.write_dint(1, 4, 123456) {
    //     //     Ok(_) => println!("写入DInt值 DB1.DBD4 = 123456 成功"),
    //     //     Err(e) => println!("写入DInt失败: {}", e),
    //     // }
    //     // println!();

    //     // === 示例3: 读写浮点数 ===
    //     println!("=== 示例3: 读写浮点数 ===");

    //     // 测试写入Real性能
    //     let start = Instant::now();
    //     match plc.write_real(3, 14, 3.14159) {
    //         Ok(_) => {
    //             let duration = start.elapsed();
    //             println!("写入Real值 DB3.DBD14 = 3.14159 成功");
    //             println!("写入耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("写入Real失败: {}", e),
    //     }

    //     // 测试读取Real性能
    //     let start = Instant::now();
    //     match plc.read_real(3, 14) {
    //         Ok(value) => {
    //             let duration = start.elapsed();
    //             println!("读取Real值 DB3.DBD14: {}", value);
    //             println!("读取耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("读取Real失败: {}", e),
    //     }
    //     println!();

    //     // === 示例4: 读写字符串 ===
    //     println!("=== 示例4: 读写字符串 ===");

    //     // 测试读取GBK字符串性能
    //     let start = Instant::now();
    //     match plc.read_string_gbk(3, 18, 254) {
    //         Ok(value) => {
    //             let duration = start.elapsed();
    //             println!("读取String值 (GBK解码): '{}'", value);
    //             println!("读取耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("读取String(GBK)失败: {}", e),
    //     }

    //     // 测试写入GBK字符串性能
    //     let start = Instant::now();
    //     match plc.write_string_gbk(3, 18, 254, "hello world") {
    //         Ok(_) => {
    //             let duration = start.elapsed();
    //             println!("写入GBK字符串成功");
    //             println!("写入耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("写入GBK字符串失败: {}", e),
    //     }
    //     println!();

    //     // === 示例5: 读写DTL日期时间 ===
    //     println!("=== 示例5: 读写DTL日期时间 ===");

    //     // 测试读取DTL性能
    //     let start = Instant::now();
    //     match plc.read_dtl(3, 0) {
    //         Ok(datetime) => {
    //             let duration = start.elapsed();
    //             println!("读取DTL时间: {}", datetime.format("%Y-%m-%d %H:%M:%S"));
    //             println!("读取耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("读取DTL失败: {}", e),
    //     }

    //     // 测试写入DTL性能
    //     let now = chrono::Local::now().naive_local();
    //     let start = Instant::now();
    //     match plc.write_dtl(3, 0, &now) {
    //         Ok(_) => {
    //             let duration = start.elapsed();
    //             println!("写入DTL时间成功: {}", now.format("%Y-%m-%d %H:%M:%S"));
    //             println!("写入耗时: {:?} ({:.3}ms)", duration, duration.as_secs_f64() * 1000.0);
    //         }
    //         Err(e) => println!("写入DTL失败: {}", e),
    //     }
    //     println!();

    //     // === 示例6: 使用订阅功能监控值的变化 ===
    //     println!("=== 示例6: 使用订阅功能监控值的变化（运行10秒）===");
    //     println!("开始监控 DB3.DBW276 的变化...\n");

    //     let start_time = Instant::now();
    //     let change_count = Arc::new(Mutex::new(0));
    //     let change_count_clone = change_count.clone();

    //     plc.subscribe_word(
    //         3,
    //         276,
    //         100, // 每100ms轮询一次
    //         Some(100), // 运行10秒
    //         move |old_value, new_value| {
    //             let mut count = change_count_clone.lock().unwrap();
    //             *count += 1;
    //             println!(
    //                 "[{:>6.3}s] 值变化: {} -> {} (第{}次变化)",
    //                 start_time.elapsed().as_secs_f64(),
    //                 old_value,
    //                 new_value,
    //                 *count
    //             );
    //         },
    //     )?;

    //     let final_count = *change_count.lock().unwrap();
    //     println!("\n监控结束");
    //     println!("总运行时间: {:.2}秒", start_time.elapsed().as_secs_f64());
    //     println!("检测到变化次数: {}", final_count);
    //     println!();

    //     // === 示例7: 同时监控多个值（使用线程）===
    //     // println!("=== 示例7: 同时监控Bool和Real值（运行5秒）===");

    //     // let plc_bool = PlcManager::new(config.clone())?;
    //     // plc_bool.connect()?;

    //     // let plc_real = PlcManager::new(config.clone())?;
    //     // plc_real.connect()?;

    //     // // 创建Bool监控线程
    //     // let bool_handle = std::thread::spawn(move || {
    //     //     let start_time = Instant::now();
    //     //     plc_bool.subscribe_bool(
    //     //         3, 12, 0,
    //     //         200, // 每200ms轮询
    //     //         Some(5), // 运行5秒
    //     //         move |old, new| {
    //     //             println!(
    //     //                 "[Bool {:>6.3}s] DB3.DBX12.0: {} -> {}",
    //     //                 start_time.elapsed().as_secs_f64(),
    //     //                 old,
    //     //                 new
    //     //             );
    //     //         },
    //     //     )
    //     // });

    //     // // 创建Real监控线程
    //     // let real_handle = std::thread::spawn(move || {
    //     //     let start_time = Instant::now();
    //     //     plc_real.subscribe_real(
    //     //         3, 14,
    //     //         200, // 每200ms轮询
    //     //         Some(5), // 运行5秒
    //     //         0.01, // 变化超过0.01才触发
    //     //         move |old, new| {
    //     //             println!(
    //     //                 "[Real {:>6.3}s] DB3.DBD14: {:.3} -> {:.3}",
    //     //                 start_time.elapsed().as_secs_f64(),
    //     //                 old,
    //     //                 new
    //     //             );
    //     //         },
    //     //     )
    //     // });

    //     // // 等待监控线程完成
    //     // bool_handle.join().unwrap()?;
    //     // real_handle.join().unwrap()?;

    //     // println!("\n多值监控结束");
    //     // println!();

    //     // // === 示例5: 直接读写字节数组 ===
    //     // println!("=== 示例5: 直接读写字节数组 ===");
    //     // // 读取 DB1.DBB50, 长度10字节
    //     // match plc.read_db(1, 50, 10) {
    //     //     Ok(data) => println!("读取字节数组 DB1.DBB50[10]: {:?}", data),
    //     //     Err(e) => println!("读取字节数组失败: {}", e),
    //     // }

    //     // // 写入字节数组
    //     // let write_data = vec![0x01, 0x02, 0x03, 0x04, 0x05];
    //     // match plc.write_db(1, 50, &write_data) {
    //     //     Ok(_) => println!("写入字节数组 DB1.DBB50 成功: {:?}", write_data),
    //     //     Err(e) => println!("写入字节数组失败: {}", e),
    //     // }
    // } else {
    //     println!("PLC连接状态: 未连接");
    // }

    // // 断开连接
    // plc.disconnect()?;
    // println!("\n程序结束");

    // ========================================
    // SQL Server 示例
    // ========================================
    println!("\n\n=== SQL Server 数据库操作示例 ===\n");

    // 创建SQL Server配置（请根据实际情况修改）
    let sql_config = SqlServerConfig::new(
        "172.31.241.77",     // 服务器地址
        1433,            // 端口
        "devcomm",        // 数据库名
        "sa",            // 用户名
        "Y.sa123456",  // 密码
    );

    let mut sql = SqlServerManager::new(sql_config);

    // 连接到SQL Server
    match sql.connect().await {
        Ok(_) => {
            println!("SQL Server连接状态: 已连接\n");

            // // === 示例1: 创建表 ===
            // println!("=== 示例1: 创建测试表 ===");
            // let create_table = "
            //     IF NOT EXISTS (SELECT * FROM sysobjects WHERE name='PLCData' AND xtype='U')
            //     CREATE TABLE PLCData (
            //         Id INT PRIMARY KEY IDENTITY(1,1),
            //         TagName NVARCHAR(100) NOT NULL,
            //         Value FLOAT NOT NULL,
            //         Timestamp DATETIME2 NOT NULL DEFAULT GETDATE(),
            //         Description NVARCHAR(255)
            //     )
            // ";

            // match sql.execute(create_table).await {
            //     Ok(_) => println!("表创建成功或已存在"),
            //     Err(e) => println!("创建表失败: {}", e),
            // }
            // println!();

            // // === 示例2: 插入数据 ===
            // println!("=== 示例2: 插入数据 ===");

            // let insert_sql = "
            //     INSERT INTO PLCData (TagName, Value, Description)
            //     VALUES ('Temperature', 25.5, '车间温度')
            // ";

            // match sql.execute(insert_sql).await {
            //     Ok(rows) => println!("插入成功，影响行数: {}", rows),
            //     Err(e) => println!("插入失败: {}", e),
            // }

            // // 插入更多数据
            // let insert_sql2 = "
            //     INSERT INTO PLCData (TagName, Value, Description)
            //     VALUES
            //         ('Pressure', 101.3, '气压值'),
            //         ('Speed', 1234.0, '电机转速'),
            //         ('Position', 276.0, '位置坐标')
            // ";

            // match sql.execute(insert_sql2).await {
            //     Ok(rows) => println!("批量插入成功，影响行数: {}", rows),
            //     Err(e) => println!("批量插入失败: {}", e),
            // }
            // println!();

            // // === 示例3: 查询数据 ===
            // println!("=== 示例3: 查询数据 ===");

            // let query_sql = "SELECT TOP 10 * FROM PLCData ORDER BY Id DESC";

            // match sql.query(query_sql).await {
            //     Ok(rows) => {
            //         println!("查询到 {} 条记录:", rows.len());
            //         for row in rows {
            //             let id: i32 = row.get("Id").unwrap_or(0);
            //             let tag_name: &str = row.get("TagName").unwrap_or("");
            //             let value: f64 = row.get("Value").unwrap_or(0.0);
            //             let description: Option<&str> = row.get("Description");

            //             println!(
            //                 "  ID: {}, Tag: {}, Value: {:.2}, Desc: {}",
            //                 id,
            //                 tag_name,
            //                 value,
            //                 description.unwrap_or("无")
            //             );
            //         }
            //     }
            //     Err(e) => println!("查询失败: {}", e),
            // }
            // println!();

            // // === 示例4: 更新数据 ===
            // println!("=== 示例4: 更新数据 ===");

            // let update_sql = "
            //     UPDATE PLCData
            //     SET Value = 26.8, Description = '更新后的车间温度'
            //     WHERE TagName = 'Temperature'
            // ";

            // match sql.execute(update_sql).await {
            //     Ok(rows) => println!("更新成功，影响行数: {}", rows),
            //     Err(e) => println!("更新失败: {}", e),
            // }
            // println!();

            // // === 示例5: 删除数据 ===
            // println!("=== 示例5: 删除数据 ===");

            // let delete_sql = "
            //     DELETE FROM PLCData
            //     WHERE TagName = 'Position'
            // ";

            // match sql.execute(delete_sql).await {
            //     Ok(rows) => println!("删除成功，影响行数: {}", rows),
            //     Err(e) => println!("删除失败: {}", e),
            // }
            // println!();

            // // === 示例6: 使用事务 ===
            // println!("=== 示例6: 使用事务 ===");

            // match sql.begin_transaction().await {
            //     Ok(_) => {
            //         println!("事务已开始");

            //         // 插入数据
            //         let result = sql
            //             .execute("INSERT INTO PLCData (TagName, Value) VALUES ('Test1', 100.0)")
            //             .await;

            //         if result.is_ok() {
            //             // 提交事务
            //             match sql.commit_transaction().await {
            //                 Ok(_) => println!("事务提交成功"),
            //                 Err(e) => println!("事务提交失败: {}", e),
            //             }
            //         } else {
            //             // 回滚事务
            //             match sql.rollback_transaction().await {
            //                 Ok(_) => println!("事务已回滚"),
            //                 Err(e) => println!("事务回滚失败: {}", e),
            //             }
            //         }
            //     }
            //     Err(e) => println!("开始事务失败: {}", e),
            // }
            // println!();

            // === 示例7: PLC数据存储到SQL Server ===
            println!("=== 示例7: 将PLC数据存储到数据库 ===");

            // 重新连接PLC
            let plc_for_db = PlcManager::new(PlcConfig::new("169.254.213.138", 0, 1))?;
            plc_for_db.connect()?;

            // 读取PLC数据
            if let Ok(word_value) = plc_for_db.read_word(3, 276) {
                let insert_plc_data = format!(
                    "INSERT INTO PLCData (TagName, Value, Description) VALUES ('DB3.DBW276', {}, 'PLC Word值')",
                    word_value
                );

                match sql.execute(&insert_plc_data).await {
                    Ok(_) => println!("PLC数据存储成功: DB3.DBW276 = {}", word_value),
                    Err(e) => println!("PLC数据存储失败: {}", e),
                }
            }

            plc_for_db.disconnect()?;
            println!();
        }
        Err(e) => {
            println!("SQL Server连接失败: {}", e);
            println!("请确保SQL Server正在运行，并修改连接参数");
        }
    }

    println!("\n=== 所有示例执行完成 ===");

    Ok(())
}
