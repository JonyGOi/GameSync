//! Descobre o idioma da interface do sistema operacional.
//!
//! A interface do GameSync só tem três idiomas; o resto cai no inglês. O
//! backend responde com um código curto ("pt-BR", "en" ou "es") e o frontend
//! decide o que fazer (o usuário pode trocar depois em Configurações).

/// Idioma padrão quando o sistema não informa nada útil.
pub const FALLBACK_LANGUAGE: &str = "en";

/// Converte qualquer código de idioma vindo do sistema (`"pt_PT"`, `"pt-BR"`,
/// `"en_US.UTF-8"`, `"es-419"`, `"de-DE"`, `""`…) para um dos códigos que a
/// interface entende. Nunca falha: o que não for reconhecido vira `"en"`.
///
/// É uma função pura justamente para poder ser testada sem depender do SO.
pub fn map_language_code(raw: &str) -> &'static str {
    // "pt_BR.UTF-8@euro" -> "pt"
    let language = raw
        .trim()
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match language.as_str() {
        "pt" => "pt-BR",
        "es" => "es",
        _ => FALLBACK_LANGUAGE,
    }
}

/// `true` quando o código é um dos idiomas que a interface realmente tem.
pub fn is_supported(raw: &str) -> bool {
    let normalized = raw.trim().to_ascii_lowercase().replace('_', "-");
    matches!(normalized.as_str(), "pt-br" | "en" | "es")
}

/// Lê o idioma da interface do sistema e o devolve já mapeado.
pub fn system_language() -> &'static str {
    let raw = raw_system_language().unwrap_or_default();
    let mapped = map_language_code(&raw);
    log::info!("Idioma do sistema: {raw:?} -> {mapped}");
    mapped
}

/// Código cru do sistema, no formato que o SO usa ("pt-BR", "pt_BR.UTF-8"…).
/// `None` quando não há como descobrir.
fn raw_system_language() -> Option<String> {
    platform_language().or_else(env_language)
}

/// Variáveis de ambiente comuns no Linux/macOS e também respeitadas no Windows
/// quando o usuário as define de propósito.
fn env_language() -> Option<String> {
    // LC_ALL manda em tudo; depois a preferência de idioma em geral e, por
    // fim, LANG, que costuma ser o padrão da sessão.
    ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .map(|value| value.trim().to_string())
        // "C" e "POSIX" querem dizer "sem idioma definido", não inglês.
        .find(|value| !value.is_empty() && value != "C" && value != "POSIX")
}

#[cfg(windows)]
fn platform_language() -> Option<String> {
    const LOCALE_NAME_MAX_LENGTH: usize = 85;

    // Nome do locale do usuário, ex.: "pt-BR" ou "en-US".
    let mut buffer = [0u16; LOCALE_NAME_MAX_LENGTH];
    // SAFETY: buffer tem o tamanho máximo que a API aceita.
    let length = unsafe {
        windows_sys::Win32::Globalization::GetUserDefaultLocaleName(
            buffer.as_mut_ptr(),
            LOCALE_NAME_MAX_LENGTH as i32,
        )
    };
    if length > 0 {
        let name = String::from_utf16_lossy(&buffer[..length as usize - 1]);
        if !name.is_empty() && name != "C" {
            return Some(name);
        }
    }

    // Plano B (antes do Windows Vista o nome de locale não existia): o LANGID
    // da interface. Comparamos com os LANGIDs padrão de cada idioma; a
    // variante (pt-PT x pt-BR) não importa aqui porque as duas mostram "pt-BR".
    // SAFETY: sem argumentos e sem ponteiros.
    let lang_id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    match lang_id & 0x03FF {
        0x09 => Some("en_US".to_string()), // LANG_ENGLISH
        0x0A => Some("es_ES".to_string()), // LANG_SPANISH
        0x16 => Some("pt_BR".to_string()), // LANG_PORTUGUESE
        _ => None,
    }
}

#[cfg(target_os = "macos")]
fn platform_language() -> Option<String> {
    // `defaults read -g AppleLocale` devolve algo como "pt_BR"; é o mesmo
    // caminho barato usado por outras ferramentas. Sem janela no console.
    let output = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

#[cfg(all(not(windows), not(target_os = "macos")))]
fn platform_language() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_portuguese_variants_to_brazil() {
        assert_eq!(map_language_code("pt_BR"), "pt-BR");
        assert_eq!(map_language_code("pt-BR"), "pt-BR");
        assert_eq!(map_language_code("pt_PT"), "pt-BR");
        assert_eq!(map_language_code("pt_PT.UTF-8"), "pt-BR");
        assert_eq!(map_language_code(" pt-br "), "pt-BR");
        assert_eq!(map_language_code("pt_BR.UTF-8@euro"), "pt-BR");
    }

    #[test]
    fn maps_supported_languages() {
        assert_eq!(map_language_code("en_US"), "en");
        assert_eq!(map_language_code("en-GB"), "en");
        assert_eq!(map_language_code("en_US.UTF-8"), "en");
        assert_eq!(map_language_code("es_ES"), "es");
        assert_eq!(map_language_code("es-419"), "es");
    }

    #[test]
    fn unknown_languages_fall_back_to_english() {
        assert_eq!(map_language_code(""), "en");
        assert_eq!(map_language_code("   "), "en");
        assert_eq!(map_language_code("de-DE"), "en");
        assert_eq!(map_language_code("fr_FR.UTF-8"), "en");
        assert_eq!(map_language_code("C"), "en");
        assert_eq!(map_language_code("POSIX"), "en");
        assert_eq!(map_language_code("zh_Hans_CN"), "en");
    }

    #[test]
    fn every_result_is_a_code_the_ui_knows() {
        for raw in ["pt_PT", "en", "es", "de", "ja_JP", "", "xx_YY"] {
            let code = map_language_code(raw);
            assert!(
                matches!(code, "pt-BR" | "en" | "es"),
                "{raw:?} gerou {code:?}, que a interface não conhece"
            );
        }
    }

    #[test]
    fn supported_codes_are_exactly_the_ui_languages() {
        assert!(is_supported("pt-BR"));
        assert!(is_supported("pt-br"));
        assert!(is_supported("en"));
        assert!(is_supported("es"));
        assert!(is_supported(" ES "));
        assert!(!is_supported("pt-PT"));
        assert!(!is_supported("en-US"));
        assert!(!is_supported("fr"));
        assert!(!is_supported(""));
    }

    #[test]
    fn system_language_is_always_a_known_code() {
        let code = system_language();
        assert!(matches!(code, "pt-BR" | "en" | "es"));
        assert_eq!(code, map_language_code(&raw_system_language().unwrap_or_default()));
    }
}
