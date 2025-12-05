// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use s7_sqlserver_lib::app_state::AppState;
use s7_sqlserver_lib::commands::*;
use s7_sqlserver_lib::database::Database;
use std::path::PathBuf;

fn main() {
    // 获取应用数据目录
    let app_data_dir = dirs::data_local_dir()
        .map(|d| d.join("s7_sqlserver"))
        .unwrap_or_else(|| PathBuf::from("."));

    // 确保目录存在
    std::fs::create_dir_all(&app_data_dir).expect("无法创建应用数据目录");

    // 数据库路径
    let db_path = app_data_dir.join("app.db");
    println!("数据库路径: {:?}", db_path);

    // 初始化数据库
    let database = Database::new(&db_path).expect("无法初始化数据库");

    // 创建应用状态
    let app_state = AppState::new(database);

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            login,
            logout,
            check_login,
            change_password,
            get_plc_configs,
            save_plc_config,
            delete_plc_config,
            get_sqlserver_configs,
            save_sqlserver_config,
            delete_sqlserver_config,
            connect_plc,
            disconnect_plc,
            connect_sqlserver,
            disconnect_sqlserver,
            get_connection_status,
            test_plc_connection,
            test_sqlserver_connection,
        ])
        .run(tauri::generate_context!())
        .expect("启动Tauri应用时出错");
}
