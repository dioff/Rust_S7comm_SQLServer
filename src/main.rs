// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use s7_sqlserver_lib::app_state::AppState;
use s7_sqlserver_lib::commands::*;
use s7_sqlserver_lib::database::Database;
use std::path::PathBuf;
use tauri::Manager;
use tauri::menu::{Menu, MenuItem};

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
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // 获取托盘图标
            let tray = app.tray_by_id("main-tray");
            if let Some(tray) = tray {
                // 创建托盘菜单
                let show_item = MenuItem::with_id(app, "show", "显示窗口", true, None::<&str>)?;
                let quit_item = MenuItem::with_id(app, "quit", "退出程序", true, None::<&str>)?;
                let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

                // 设置托盘菜单
                tray.set_menu(Some(menu))?;
                tray.set_tooltip(Some("中间表通讯插件"))?;

                // 处理托盘菜单事件
                tray.on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "quit" => {
                            std::process::exit(0);
                        }
                        _ => {}
                    }
                });

                // 处理托盘图标双击事件
                tray.on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::DoubleClick { .. } = event {
                        if let Some(app) = tray.app_handle().get_webview_window("main") {
                            let _ = app.show();
                            let _ = app.set_focus();
                        }
                    }
                });
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // 阻止默认关闭行为
                api.prevent_close();
                // 隐藏窗口到系统托盘
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            login,
            logout,
            check_login,
            get_user_role,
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
            toggle_heartbeat,
            check_heartbeat_timeout,
            start_business_handler,
            stop_business_handler,
            get_business_handler_status,
            get_gluing_logs,
            get_gluing_logs_count,
            search_gluing_logs,
            search_gluing_logs_count,
            get_wiring_logs,
            get_wiring_logs_count,
            search_wiring_logs,
            search_wiring_logs_count,
            // TAG配置管理命令
            get_plc_tags,
            save_plc_tag,
            delete_plc_tag,
            get_tag_templates,
            initialize_default_tags,
            read_tag_real_time_value,
        ])
        .run(tauri::generate_context!())
        .expect("启动Tauri应用时出错");
}
