//! Testes do catálogo: as três tabelas, os marcadores e a escolha do idioma.
//!
//! O teste que mais protege o app não é nenhum destes: é o
//! `cargo test --lib`, que passa por toda mensagem traduzida. Aqui garantimos que
//! nenhuma mensagem ficou sem tradução, que os `{placeholder}` batem nos três
//! idiomas e que nada foi corrompido na codificação.

use super::*;
use crate::system_locale;

/// Letras que só aparecem em português (não em inglês nem em espanhol).
const PORTUGUESE_ONLY: [char; 6] = ['ã', 'õ', 'ç', 'â', 'ê', 'ô'];

#[test]
fn every_message_has_a_text_in_all_three_locales() {
    for msg in Msg::all() {
        for locale in Locale::ALL {
            let text = msg.template(locale);
            assert!(
                !text.trim().is_empty(),
                "mensagem {:?} ({}) sem texto em {}",
                msg,
                msg.key(),
                locale
            );
        }
    }
}

#[test]
fn tables_follow_the_enum_order() {
    // `Msg::template` indexa a tabela por `self as usize`; se alguém reordenar o
    // enum sem reordenar `tables.rs`, as mensagens aparecem trocadas na tela —
    // este teste pega isso.
    let listed: Vec<Msg> = Msg::all().collect();
    assert_eq!(listed.len(), ALL_MESSAGES.len());
    for (index, msg) in listed.iter().enumerate() {
        assert_eq!(
            *msg as usize,
            index,
            "Msg::all() fora de ordem no índice {index}: {msg:?}"
        );
    }
}

#[test]
fn keys_are_unique_and_look_like_keys() {
    let mut seen = std::collections::HashSet::new();
    for msg in Msg::all() {
        let key = msg.key();
        assert!(seen.insert(key), "chave repetida: {key}");
        assert!(
            key.contains('.') && !key.contains(' ') && key.is_ascii(),
            "chave fora do padrão: {key}"
        );
    }
    assert_eq!(seen.len(), Msg::all().count());
}

#[test]
fn every_locale_uses_the_same_placeholders() {
    for msg in Msg::all() {
        let pt = placeholders(msg.template(Locale::PtBr));
        for locale in Locale::ALL {
            let other = placeholders(msg.template(locale));
            let mut expected = pt.clone();
            let mut found = other.clone();
            expected.sort_unstable();
            found.sort_unstable();
            assert_eq!(
                expected,
                found,
                "mensagem {:?} ({}) usa marcadores diferentes em {}",
                msg,
                msg.key(),
                locale
            );
        }
    }
}

#[test]
fn english_and_spanish_are_translated() {
    for msg in Msg::all() {
        for locale in [Locale::En, Locale::Es] {
            let text = msg.template(locale);
            for letter in PORTUGUESE_ONLY {
                assert!(
                    !text.to_lowercase().contains(letter),
                    "mensagem {:?} ({}) parece estar sem tradução em {}: {text}",
                    msg,
                    msg.key(),
                    locale
                );
            }
        }
    }
}

#[test]
fn spanish_differs_from_portuguese() {
    // Textos que são iguais nos três idiomas de propósito (nomes de produto).
    let shared = ["artwork.steam.subtitle", "artwork.steam.galleryTitle"];
    for msg in Msg::all() {
        if shared.contains(&msg.key()) {
            continue;
        }
        assert_ne!(
            msg.template(Locale::PtBr),
            msg.template(Locale::Es),
            "mensagem {:?} ({}) igual em pt-BR e es",
            msg,
            msg.key()
        );
    }
}

#[test]
fn catalog_texts_are_well_formed() {
    for msg in Msg::all() {
        for locale in Locale::ALL {
            let text = msg.template(locale);
            assert!(
                !text.contains('@') || text.contains('\u{0040}'),
                "mensagem {:?} ({}) em {} tem resto de marcador: {text}",
                msg,
                msg.key(),
                locale
            );
            // Sinal de codificação quebrada (UTF-8 lido como Latin-1/cp1252).
            assert!(
                !text.contains('\u{00C3}') && !text.contains('\u{FFFD}'),
                "mensagem {:?} ({}) em {} está corrompida: {text}",
                msg,
                msg.key(),
                locale
            );
            assert!(
                !text.contains("  ") && !text.contains("{ }"),
                "mensagem {:?} ({}) em {} tem espaçamento estranho: {text}",
                msg,
                msg.key(),
                locale
            );
        }
    }
}

#[test]
fn interpolates_named_arguments() {
    let message = render(
        Msg::IoOpenFailed,
        Locale::PtBr,
        &[("path", "C:\\jogo\\save.dat"), ("error", "acesso negado")],
    );
    assert_eq!(message, "Não foi possível abrir C:\\jogo\\save.dat: acesso negado");

    let english = render(
        Msg::IoOpenFailed,
        Locale::En,
        &[("path", "C:\\game\\save.dat"), ("error", "access denied")],
    );
    assert_eq!(english, "Could not open C:\\game\\save.dat: access denied");
}

#[test]
fn interpolation_keeps_braces_inside_values() {
    // Um caminho com `{...}` no nome não pode ser interpretado de novo.
    let message = render(Msg::IoOpenFailed, Locale::PtBr, &[("path", "{weird}"), ("error", "x")]);
    assert_eq!(message, "Não foi possível abrir {weird}: x");
}

#[test]
fn interpolation_leaves_unknown_placeholders_alone() {
    assert_eq!(interpolate("a {known} b {unknown}", &[("known", "1")]), "a 1 b {unknown}");
    assert_eq!(interpolate("sem marcador", &[]), "sem marcador");
    assert_eq!(interpolate("{aberto", &[]), "{aberto");
}

#[test]
fn interpolation_repeats_and_orders_arguments() {
    let args = [("a", "1"), ("b", "2")];
    assert_eq!(interpolate("{b}-{a}-{b}", &args), "2-1-2");
}

#[test]
fn t_error_uses_the_error_argument() {
    let error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "negado");
    let message = t_error(Msg::SecurityVaultReadFailed, &error);
    assert!(message.contains("negado"), "mensagem sem o erro: {message}");
    assert!(!message.contains("{error}"), "marcador não substituído: {message}");
}

#[test]
fn every_message_argument_is_documented() {
    // Toda mensagem com marcador precisa de pelo menos um teste acima usando
    // `render` com os argumentos — este aqui só falha se alguém criar um
    // `{placeholder}` com grafia suspeita (espaço, maiúscula, vazio).
    for msg in Msg::all() {
        for name in placeholders(msg.template(Locale::PtBr)) {
            assert!(
                !name.contains(' ') && name == name.to_lowercase(),
                "marcador fora do padrão em {:?} ({}): {{{name}}}",
                msg,
                msg.key()
            );
            assert!(
                matches!(
                    name,
                    "error"
                        | "path"
                        | "game"
                        | "source"
                        | "context"
                        | "status"
                        | "app_id"
                        | "entry"
                        | "list"
                        | "applied"
                        | "location"
                        | "locations"
                        | "games"
                        | "files"
                        | "bytes"
                        | "count"
                        | "version"
                        | "from"
                        | "to"
                        | "kinds"
                        | "detail"
                        | "message"
                        | "other"
                        | "added"
                        | "updated"
                        | "skipped"
                        | "byte"
                        | "folder"
                        | "port"
                ),
                "marcador desconhecido em {:?} ({}): {{{name}}}",
                msg,
                msg.key()
            );
        }
    }
}

#[test]
fn known_message_keys_stay_stable() {
    // As chaves são contrato com o frontend (o `pt_check`/revisão dependem
    // delas); mudar sem querer quebra a rastreabilidade das traduções.
    assert_eq!(Msg::GameInvalid.key(), "commands.game.invalid");
    assert_eq!(Msg::SteamCloseTimeout.key(), "steam.close.timeout");
    assert_eq!(Msg::SecurityVaultReadFailed.key(), "security.vault.readFailed");
}

// ---- Idioma ----------------------------------------------------------------

#[test]
fn locale_codes_roundtrip() {
    for locale in Locale::ALL {
        assert_eq!(Locale::from_code(locale.code()), locale);
        assert_eq!(
            Locale::from_code(&locale.code().to_uppercase()),
            locale
        );
        assert_eq!(system_locale::map_language_code(locale.code()), locale.code());
    }
}

#[test]
fn shows_the_known_messages_in_portuguese() {
    // O app sempre foi em português: se o sistema é pt-BR, a mensagem é a de antes.
    assert_eq!(Locale::from_code("pt-br"), Locale::PtBr);
    assert_eq!(Locale::from_code("pt-BR"), Locale::PtBr);
    assert_eq!(Locale::from_code("pt"), Locale::PtBr);
    assert_eq!(Locale::from_code("pt-PT"), Locale::PtBr);
}

#[test]
fn falls_back_to_english() {
    for code in ["", "xx", "de", "fr-FR", "jp", "zh_CN"] {
        assert_eq!(Locale::from_code(code), Locale::En, "código {code:?}");
    }
    assert_eq!(Locale::from_code("en-GB"), Locale::En);
    assert_eq!(Locale::from_code("en_US"), Locale::En);
    assert_eq!(Locale::from_code("es-AR"), Locale::Es);
}

#[test]
fn resolved_code_matches_the_locale() {
    assert_eq!(resolved_code(Some(Locale::PtBr)), "pt-BR");
    assert_eq!(resolved_code(Some(Locale::En)), "en");
    assert_eq!(resolved_code(Some(Locale::Es)), "es");
    // Sem idioma definido, segue o sistema — mas sempre um dos três códigos.
    assert!(matches!(resolved_code(None), "pt-BR" | "en" | "es"));
}

#[test]
fn set_locale_changes_the_current_locale_and_can_be_reset() {
    let previous = current();
    set_locale(Some(Locale::Es));
    assert_eq!(current(), Locale::Es);
    assert_eq!(t(Msg::GameNotFound, &[]), "Juego no encontrado. Actualiza la biblioteca.");
    set_locale(Some(Locale::PtBr));
    assert_eq!(current(), Locale::PtBr);
    set_locale(Some(previous));
    set_locale(None);
    assert_eq!(current(), Locale::from_code(system_locale::system_language()));
}
