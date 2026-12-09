mod commands;
mod config;
mod games;
mod metadata;
mod security;
mod steam_shortcuts;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::LogDir {
                        file_name: Some("gamesync".into()),
                    },
                ))
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Stdout,
                ))
                .build(),
        )
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            std::fs::create_dir_all(&config_dir)?;
            log::info!("GameSync iniciado; configuração em {:?}", config_dir);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::scan_games,
            commands::get_config,
            commands::add_manual_folders,
            commands::remove_manual_folder,
            commands::steamgriddb_status,
            commands::set_steamgriddb_key,
            commands::remove_steamgriddb_key,
            commands::search_steamgriddb,
            commands::steamgriddb_gallery,
            commands::steamgriddb_assets,
            commands::apply_steamgriddb_artwork,
            commands::apply_best_steamgriddb_artwork,
            commands::clear_game_artwork,
            commands::metadata_cache_size,
            commands::clear_metadata_cache,
            commands::steam_shortcut_status,
            commands::list_steam_shortcuts,
            commands::add_games_to_steam,
            commands::remove_games_from_steam,
            commands::remove_owned_steam_shortcuts,
            commands::save_metadata_settings,
            commands::save_steam_settings,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o GameSync");
}
