// Testes de integração que agem na Steam real desta máquina.
//
// Rodam com: cargo test --test steam_real -- --ignored --nocapture
use gamesync_lib::config::AppConfig;
use gamesync_lib::steam_shortcuts::{self, BinValue};

fn nome(entry: &BinValue) -> String {
    match entry {
        BinValue::Map(itens) => itens
            .iter()
            .find(|(k, _)| k == "AppName")
            .and_then(|(_, v)| match v {
                BinValue::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "?".to_string()),
        _ => "?".to_string(),
    }
}

#[test]
#[ignore]
fn mostra_o_perfil_e_os_atalhos_que_o_app_usa() {
    let config = AppConfig::default();
    let (root, user, path) = steam_shortcuts::context_public(&config).expect("sem Steam");
    println!(
        "steam: {}\nperfil: {}\narquivo: {}",
        root.display(),
        user,
        path.display()
    );
    let entries = steam_shortcuts::read_entries_public(&path).expect("ler");
    println!("\n=== {} atalhos ===", entries.len());
    for (chave, entry) in &entries {
        println!("  [{chave}] {}", nome(entry));
    }
}

/// Adiciona à Steam os jogos que não são da Steam, usando exatamente o que o
/// botão "Adicionar à Steam" do app faz (`steam_shortcuts::add_games`).
#[test]
#[ignore]
fn adiciona_os_jogos_nao_steam_no_perfil_real() {
    let config = AppConfig::default();
    let (_, user, path) = steam_shortcuts::context_public(&config).expect("sem Steam");
    println!("perfil: {user}\narquivo: {}", path.display());

    let jogos: Vec<_> = gamesync_lib::games::scan_all(&config.manual_folders)
        .games
        .into_iter()
        .filter(|game| game.launcher != gamesync_lib::games::Launcher::Steam)
        .collect();
    println!("jogos fora da Steam encontrados: {}", jogos.len());
    for game in &jogos {
        println!("  - {} ({:?})", game.name, game.launcher);
    }

    let resultado = steam_shortcuts::add_games(&config, &jogos).expect("adicionar");
    println!(
        "\nadicionados={} atualizados={} ignorados={}",
        resultado.added, resultado.updated, resultado.skipped
    );
    if !resultado.no_executable.is_empty() {
        println!("sem executável: {:?}", resultado.no_executable);
    }

    let entries = steam_shortcuts::read_entries_public(&path).expect("reler");
    println!("\n=== depois: {} atalhos ===", entries.len());
    for (chave, entry) in &entries {
        println!("  [{chave}] {}", nome(entry));
    }
}
