mod archive;
mod commands;
pub mod config;
pub mod games;
mod i18n;
mod metadata;
mod paths;
mod saves;
mod security;
pub mod steam_shortcuts;
mod system_locale;

// Os testes de integração (tests/) precisam enxergar a lógica de atalhos da
// Steam e os jogos como o app os vê. Não muda nada no binário final.
#[doc(hidden)]
pub mod testes_internos {
    pub use crate::config::AppConfig;
    pub use crate::games::scanners::steam;
    pub use crate::games::{Game, Launcher};
    pub use crate::steam_shortcuts;
}

use tauri::Emitter;

#[cfg(feature = "portable")]
use tauri::Manager;

pub fn run() {
    let mut log_builder = tauri_plugin_log::Builder::default()
        .level(log::LevelFilter::Info)
        .target(tauri_plugin_log::Target::new(
            tauri_plugin_log::TargetKind::Stdout,
        ));
    match paths::portable_log_dir() {
        Some(dir) => {
            log_builder = log_builder.target(tauri_plugin_log::Target::new(
                tauri_plugin_log::TargetKind::Folder {
                    path: dir,
                    file_name: Some("gamesync".into()),
                },
            ));
        }
        None => {
            log_builder = log_builder.target(tauri_plugin_log::Target::new(
                tauri_plugin_log::TargetKind::LogDir {
                    file_name: Some("gamesync".into()),
                },
            ));
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(log_builder.build())
        .setup(|app| {
            let config_dir = paths::config_dir(app.handle())?;
            // Idioma das mensagens do backend: o salvo na configuração ou, se
            // ainda não houver, o do sistema (pt-BR é o padrão de quem é pt*).
            let saved_language = match config::load(app.handle()) {
                Ok(config) => config.language,
                Err(_) => None,
            };
            let locale = saved_language
                .as_deref()
                .filter(|code| system_locale::is_supported(code))
                .map(i18n::Locale::from_code);
            i18n::set_locale(locale);
            log::info!("Idioma do backend: {}", i18n::resolved_code(locale));
            log::info!("GameSync iniciado; configuração em {:?}", config_dir);
            #[cfg(feature = "portable")]
            if let Some(root) = paths::portable_root() {
                app.asset_protocol_scope().allow_directory(&root, true)?;
                if let Some(rclone) = saves::rclone::extract_portable_binary() {
                    log::info!("rclone portátil pronto em {:?}", rclone);
                }
            }
            // Ao abrir em outra máquina, a configuração guardada no Drive vem
            // antes de qualquer ajuste local (só se for mais nova).
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let config = match config::load(&handle) {
                    Ok(config) => config,
                    Err(error) => {
                        log::warn!("Configuração não lida no início: {error}");
                        return;
                    }
                };
                if !config.cloud.enabled
                    || !config.cloud.config_sync
                    || config.cloud.remote.is_none()
                {
                    return;
                }
                match saves::rclone::download_config(&handle, &config.cloud) {
                    Ok(report) if report.applied => {
                        log::info!("Configuração sincronizada do Drive: {}", report.message);
                        let _ = handle.emit("config-synced", report.message);
                    }
                    Ok(_) => {}
                    Err(error) => {
                        log::warn!("Não foi possível buscar a configuração do Drive: {error}");
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::scan_games,
            commands::scan_game_folder,
            commands::set_game_hidden,
            commands::clear_hidden_games,
            commands::get_config,
            commands::system_language,
            commands::save_language,
            commands::complete_onboarding,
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
            commands::auto_apply_artwork,
            commands::auto_apply_all_artwork,
            commands::search_artwork_sources,
            commands::artwork_source_gallery,
            commands::apply_external_artwork,
            commands::clear_game_artwork,
            commands::metadata_cache_size,
            commands::clear_metadata_cache,
            commands::steam_shortcut_status,
            commands::list_steam_shortcuts,
            commands::add_games_to_steam,
            commands::remove_games_from_steam,
            commands::remove_owned_steam_shortcuts,
            commands::restart_steam,
            commands::save_metadata_settings,
            commands::save_steam_settings,
            commands::save_locations,
            commands::saves_overview,
            commands::create_save_snapshot,
            commands::restore_save_snapshot,
            commands::delete_save_version,
        commands::save_version_launcher,
            commands::add_custom_save_location,
            commands::remove_custom_save_location,
            commands::set_save_location_enabled,
            commands::ludusavi_status,
            commands::refresh_ludusavi_manifest,
            commands::save_cloud_settings,
            commands::connect_google_drive,
            commands::disconnect_google_drive,
            commands::cloud_status,
            commands::cloud_sync_game,
            commands::cloud_download_version,
            commands::cloud_credentials_status,
            commands::cloud_config_push,
            commands::cloud_config_pull,
            commands::cloud_backup_all,
            commands::set_cloud_credentials,
            commands::remove_cloud_credentials,
            commands::export_save_archive,
            commands::inspect_save_archive,
            commands::import_save_archive,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o GameSync");
}
