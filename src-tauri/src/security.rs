use keyring::Entry;

const SERVICE: &str = "io.gamesync.desktop";
const STEAMGRIDDB_KEY: &str = "steamgriddb-api-key";
const CLOUD_CREDENTIALS: &str = "cloud-provider-credentials";

fn entry(name: &str) -> Result<Entry, String> {
    Entry::new(SERVICE, name)
        .map_err(|error| format!("Não foi possível acessar o cofre do sistema: {error}"))
}

pub fn set_secret(name: &str, value: &str) -> Result<(), String> {
    entry(name)?
        .set_password(value)
        .map_err(|error| format!("Não foi possível guardar a credencial no cofre: {error}"))
}

pub fn get_secret(name: &str) -> Result<Option<String>, String> {
    match entry(name)?.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(format!(
            "Não foi possível ler a credencial do cofre: {error}"
        )),
    }
}

pub fn delete_secret(name: &str) -> Result<(), String> {
    match entry(name)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(format!(
            "Não foi possível remover a credencial do cofre: {error}"
        )),
    }
}

pub fn steamgriddb_key() -> Result<Option<String>, String> {
    get_secret(STEAMGRIDDB_KEY)
}

pub fn set_steamgriddb_key(key: &str) -> Result<(), String> {
    let key = key.trim();
    if key.len() < 16
        || key.len() > 256
        || !key.chars().all(|character| character.is_ascii_graphic())
    {
        return Err("A chave da SteamGridDB parece inválida.".to_string());
    }
    set_secret(STEAMGRIDDB_KEY, key)
}

pub fn delete_steamgriddb_key() -> Result<(), String> {
    delete_secret(STEAMGRIDDB_KEY)
}

pub fn cloud_credentials() -> Result<Option<String>, String> {
    get_secret(CLOUD_CREDENTIALS)
}

pub fn set_cloud_credentials(value: &str) -> Result<(), String> {
    set_secret(CLOUD_CREDENTIALS, value)
}

pub fn delete_cloud_credentials() -> Result<(), String> {
    delete_secret(CLOUD_CREDENTIALS)
}
