use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    String(String),
    Map(BTreeMap<String, Value>),
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            Self::Map(_) => None,
        }
    }

    pub fn as_map(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Self::Map(map) => Some(map),
            Self::String(_) => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_map()?.get(key)
    }
}

pub fn parse(input: &str) -> Result<Value, String> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let tokens = tokenize(input)?;
    let mut position = 0;
    let value = parse_document(&tokens, &mut position)?;
    if position != tokens.len() {
        return Err("conteúdo inesperado depois do fim do arquivo VDF".to_string());
    }
    Ok(value)
}

fn parse_document(tokens: &[Token], position: &mut usize) -> Result<Value, String> {
    let mut map = BTreeMap::new();
    while *position < tokens.len() {
        let key = match tokens.get(*position) {
            Some(Token::String(key)) => key.clone(),
            Some(Token::Close) => return Err("fechamento VDF inesperado".to_string()),
            Some(Token::Open) => return Err("chave VDF sem nome".to_string()),
            None => break,
        };
        *position += 1;
        let value = parse_value(tokens, position)?;
        map.insert(key, value);
    }
    Ok(Value::Map(map))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    String(String),
    Open,
    Close,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let bytes = input.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b' ' | b'\t' | b'\r' | b'\n' => index += 1,
            b'/' if bytes.get(index + 1) == Some(&b'/') => {
                index += 2;
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
            }
            b'{' => {
                tokens.push(Token::Open);
                index += 1;
            }
            b'}' => {
                tokens.push(Token::Close);
                index += 1;
            }
            b'"' => {
                let (value, next) = read_quoted(input, index + 1)?;
                tokens.push(Token::String(value));
                index = next;
            }
            _ => {
                let start = index;
                while index < bytes.len()
                    && !matches!(bytes[index], b' ' | b'\t' | b'\r' | b'\n' | b'{' | b'}')
                {
                    index += 1;
                }
                tokens.push(Token::String(input[start..index].to_string()));
            }
        }
    }

    Ok(tokens)
}

fn read_quoted(input: &str, mut index: usize) -> Result<(String, usize), String> {
    let bytes = input.as_bytes();
    let mut output = String::new();
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Ok((output, index + 1)),
            b'\\' => {
                index += 1;
                let escaped = *bytes
                    .get(index)
                    .ok_or_else(|| "barra invertida no fim do arquivo VDF".to_string())?;
                output.push(match escaped {
                    b'n' => '\n',
                    b'r' => '\r',
                    b't' => '\t',
                    other => other as char,
                });
                index += 1;
            }
            _ => {
                let character = input[index..]
                    .chars()
                    .next()
                    .ok_or_else(|| "fim inesperado do arquivo VDF".to_string())?;
                output.push(character);
                index += character.len_utf8();
            }
        }
    }
    Err("string sem aspas de fechamento no arquivo VDF".to_string())
}

fn parse_value(tokens: &[Token], position: &mut usize) -> Result<Value, String> {
    match tokens.get(*position) {
        Some(Token::String(value)) => {
            *position += 1;
            Ok(Value::String(value.clone()))
        }
        Some(Token::Open) => {
            *position += 1;
            let mut map = BTreeMap::new();
            loop {
                match tokens.get(*position) {
                    Some(Token::Close) => {
                        *position += 1;
                        return Ok(Value::Map(map));
                    }
                    Some(Token::String(key)) => {
                        let key = key.clone();
                        *position += 1;
                        let value = parse_value(tokens, position)?;
                        map.insert(key, value);
                    }
                    Some(Token::Open) => {
                        return Err("chave VDF sem nome".to_string());
                    }
                    None => return Err("bloco VDF sem fechamento".to_string()),
                }
            }
        }
        Some(Token::Close) => Err("fechamento VDF inesperado".to_string()),
        None => Err("fim inesperado do arquivo VDF".to_string()),
    }
}

pub fn library_paths(document: &Value) -> Vec<String> {
    let Some(library_folders) = document.get("libraryfolders") else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    if let Some(map) = library_folders.as_map() {
        for (key, value) in map {
            if let Some(path) = value.get("path").and_then(Value::as_str) {
                paths.push(path.to_string());
            } else if key.chars().all(|character| character.is_ascii_digit()) {
                if let Some(path) = value.as_str() {
                    paths.push(path.to_string());
                }
            }
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_vdf_and_escaped_paths() {
        let document = parse(
            r#"
            "libraryfolders"
            {
                "0"
                {
                    "path" "C:\\Games\\Steam"
                    "label" ""
                    "apps" { "440" "123" }
                }
            }
            "#,
        )
        .unwrap();
        assert_eq!(library_paths(&document), vec!["C:\\Games\\Steam"]);
    }

    #[test]
    fn accepts_legacy_library_folders_shape() {
        let document = parse(
            r#""libraryfolders" { "1" "/mnt/games/SteamLibrary" }"#,
        )
        .unwrap();
        assert_eq!(library_paths(&document), vec!["/mnt/games/SteamLibrary"]);
    }

    #[test]
    fn reports_unclosed_blocks() {
        assert!(parse(r#""libraryfolders" { "0" {"#).is_err());
    }
}
