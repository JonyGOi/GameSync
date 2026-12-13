//! Catálogo das mensagens do backend (pt-BR, en e es).
//!
//! Toda mensagem que o usuário chega a ver — erro de comando (vai para o toast),
//! texto de status, aviso de varredura — sai daqui. O idioma é o mesmo que a
//! interface está exibindo: o escolhido nas Configurações (`config.language`)
//! ou, quando ninguém escolheu, o do sistema (`system_locale`).
//!
//! Como usar:
//!
//! ```ignore
//! use crate::i18n::{self, Msg};
//!
//! fn open(path: &Path) -> Result<(), String> {
//!     fs::read(path).map(|_| ()).map_err(|error| {
//!         i18n::t(Msg::IoOpenFailed, &[("path", &path.display().to_string()), ("error", &error.to_string())])
//!     })
//! }
//!
//! // Texto fixo, sem argumentos:
//! return Err(i18n::t(Msg::GameInvalid, &[]));
//! ```
//!
//! Regras (mantêm o catálogo honesto):
//!
//! - Cada mensagem é uma variante de [`Msg`] com chave estável em
//!   [`Msg::key`] (ex.: `commands.game.invalid`), no mesmo estilo das chaves do
//!   frontend. Os testes garantem que toda chave existe nos três idiomas.
//! - Os textos usam **argumentos nomeados** com o mesmo nome da variável do
//!   código (`{error}`, `{path}`…). Este módulo usa a mesma sintaxe do
//!   `format!`, então a mensagem é escrita uma vez só, sem `{}` posicional e
//!   sem risco de trocar a ordem.
//! - Argumento que falta é erro de programação: nos testes (e no build de
//!   debug) o código entra em pânico com a chave. Por isso há um teste por
//!   mensagem (em [`tables`]) com exatamente os argumentos que o código passa.
//! - `log::*!` não passa por aqui: log é para quem depura, não para o usuário.
//! - Não entram: nomes de arquivo/protocolo (`"gamesync:"`, `"manual"`),
//!   rótulos de launchers (nomes próprios) e argumentos de linha de comando.
//!
//! Textos em pt-BR não devem mudar sem motivo: são o que o app mostra a
//! maioria dos usuários.


use std::fmt::Write as _;
use std::sync::{OnceLock, RwLock};

use crate::system_locale::map_language_code;

/// Um dos idiomas que a interface e o backend sabem exibir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Locale {
    PtBr,
    En,
    Es,
}

impl Locale {
    /// Todos os idiomas, na ordem em que aparecem no catálogo.
    pub const ALL: [Locale; 3] = [Locale::PtBr, Locale::En, Locale::Es];

    /// Código usado no catálogo, na configuração e no frontend.
    pub fn code(self) -> &'static str {
        match self {
            Locale::PtBr => "pt-BR",
            Locale::En => "en",
            Locale::Es => "es",
        }
    }

    /// Converte qualquer código conhecido (`"pt-PT"`, `"en_US"`, `"es_419"`…) no
    /// idioma correspondente. O que não é reconhecido vira inglês — a mesma
    /// regra do [`crate::system_locale`], que é quem lê o idioma do SO.
    pub fn from_code(code: &str) -> Locale {
        match map_language_code(code) {
            "pt-BR" => Locale::PtBr,
            "es" => Locale::Es,
            _ => Locale::En,
        }
    }
}

impl std::fmt::Display for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

/// Mensagens do backend. O comentário em cada variante é a chave
/// ([`Msg::key`]) e o texto em pt-BR, que é o padrão histórico do app.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Msg {
    // ---- Comandos ------------------------------------------------------
    /// `commands.game.invalid` — "Jogo inválido."
    GameInvalid,
    /// `commands.scan.interrupted` — "A varredura foi interrompida: {error}"
    ScanInterrupted,
    /// `commands.folders.noneSelected` — "Nenhuma pasta foi selecionada."
    FoldersNoneSelected,
    /// `commands.folders.unreadable` — "Estas pastas não existem ou não podem ser acessadas: {list}"
    FoldersUnreadable,
    /// `commands.artwork.noCover` — "{game}: {source} não forneceu uma capa ({applied})."
    ArtworkNoCover,
    /// `commands.games.noneSelected` — "Selecione pelo menos um jogo."
    GamesNoneSelected,
    /// `commands.games.notFound` — "Os jogos selecionados não foram encontrados na última varredura."
    GamesNotFound,
    /// `commands.steam.pathMissing` — "O caminho informado para a Steam não existe."
    SteamPathMissing,
    /// `commands.steam.protonToolInvalid` — "O nome da ferramenta Proton é inválido."
    SteamProtonToolInvalid,
    /// `commands.game.notFound` — "Jogo não encontrado. Atualize a biblioteca."
    GameNotFound,
    /// `commands.cloud.providerInvalid` — "Provedor de nuvem inválido."
    CloudProviderInvalid,
    /// `commands.cloud.remoteTraversal` — "A pasta remota não pode conter .."
    CloudRemoteTraversal,
    /// `commands.drive.connectInterrupted` — "A conexão com o Google Drive foi interrompida: {error}"
    DriveConnectInterrupted,
    /// `commands.drive.connectRequiredPush` — "Conecte o Google Drive antes de enviar a configuração."
    DriveConnectRequiredPush,
    /// `commands.config.pushInterrupted` — "O envio da configuração foi interrompido: {error}"
    ConfigPushInterrupted,
    /// `commands.drive.connectRequiredPull` — "Conecte o Google Drive antes de buscar a configuração."
    DriveConnectRequiredPull,
    /// `commands.config.pullInterrupted` — "A busca da configuração foi interrompida: {error}"
    ConfigPullInterrupted,
    /// `commands.backup.interrupted` — "O backup foi interrompido: {error}"
    BackupInterrupted,
    /// `commands.rclone.configTooLarge` — "O arquivo de configuração do rclone é grande demais."
    RcloneConfigTooLarge,
    /// `commands.rclone.configInvalid` — "O conteúdo não parece um rclone.conf válido."
    RcloneConfigInvalid,
    /// `commands.backup.passwordTooShort` — "Use uma senha com pelo menos 4 caracteres."
    BackupPasswordTooShort,
    /// `commands.backup.destinationMissing` — "Escolha onde salvar o backup."
    BackupDestinationMissing,
    /// `commands.backup.locationMissing` — "O local {location} de {game} não foi encontrado neste computador."
    BackupLocationMissing,
    /// `commands.backup.gameNotInstalled` — "Alguns locais do backup não puderam ser restaurados porque o jogo não está instalado."
    BackupGameNotInstalled,
    /// `commands.backup.safetyBackupFailed` — "A restauração foi cancelada porque o backup de segurança de {game} falhou: {error}"
    BackupSafetyBackupFailed,
    /// `commands.backup.imported` — "Backup importado com sucesso: {games} jogos, {locations} locais, {files} arquivos"
    BackupImported,

    // ---- Configuração e pastas -----------------------------------------
    /// `config.readFailed` — "Não foi possível ler {path}: {error}"
    ConfigReadFailed,
    /// `config.invalid` — "O arquivo de configuração está inválido: {error}"
    ConfigInvalid,
    /// `config.dirCreateFailed` — "Não foi possível criar a pasta de configuração: {error}"
    ConfigDirCreateFailed,
    /// `config.serializeFailed` — "Não foi possível serializar a configuração: {error}"
    ConfigSerializeFailed,
    /// `config.writeFailed` — "Não foi possível gravar a configuração: {error}"
    ConfigWriteFailed,
    /// `config.finishWriteFailed` — "Não foi possível concluir a gravação da configuração: {error}"
    ConfigFinishWriteFailed,
    /// `paths.createDirFailed` — "Não foi possível criar {path}: {error}"
    PathsCreateDirFailed,
    /// `paths.configDirFailed` — "Não foi possível localizar a pasta de configuração: {error}"
    PathsConfigDirFailed,
    /// `paths.dataDirFailed` — "Não foi possível localizar a pasta de dados: {error}"
    PathsDataDirFailed,
    /// `paths.cacheUnavailable` — "Cache indisponível: {error}"
    PathsCacheUnavailable,

    // ---- Saves genéricos (usados por archive e saves) ------------------
    /// `saves.io.readFailed` — "Não foi possível ler {path}: {error}"
    IoReadFailed,
    /// `saves.io.openFailed` — "Não foi possível abrir {path}: {error}"
    IoOpenFailed,
    /// `saves.io.writeFailed` — "Não foi possível gravar {path}: {error}"
    IoWriteFailed,
    /// `saves.io.readError` — "Falha ao ler {path}: {error}"
    IoReadError,
    /// `saves.manifest.writeFailed` — "Não foi possível gravar o manifesto: {error}"
    ManifestWriteFailed,
    /// `saves.manifest.readFailed` — "Não foi possível ler o manifesto: {error}"
    ManifestReadFailed,
    /// `saves.saveFile.unnamed` — "Arquivo de save sem nome."
    SaveFileUnnamed,

    // ---- Backup ZIP (archive.rs) ---------------------------------------
    /// `archive.path.empty` — "O backup contém um caminho vazio."
    ArchivePathEmpty,
    /// `archive.path.absolute` — "O backup contém um caminho absoluto inseguro."
    ArchivePathAbsolute,
    /// `archive.path.traversal` — "O backup contém um caminho com travessia (..)."
    ArchivePathTraversal,
    /// `archive.save.outsideFolder` — "O arquivo de save está fora da pasta esperada."
    ArchiveSaveOutsideFolder,
    /// `archive.file.readFailed` — "Falha ao ler o arquivo: {error}"
    ArchiveFileReadFailed,
    /// `archive.limit.file` — "O arquivo excede o limite de segurança de 4 GB."
    ArchiveFileLimit,
    /// `archive.writeFailed` — "Falha ao gravar o backup: {error}"
    ArchiveWriteFailed,
    /// `archive.export.noGames` — "Nenhum jogo com saves para exportar."
    ArchiveExportNoGames,
    /// `archive.zip.finishFailed` — "Não foi possível finalizar o ZIP: {error}"
    ArchiveZipFinishFailed,
    /// `archive.zip.createFailed` — "Não foi possível criar o ZIP: {error}"
    ArchiveZipCreateFailed,
    /// `archive.limit.files` — "O backup excede o limite de 100.000 arquivos."
    ArchiveFilesLimit,
    /// `archive.file.tooBig` — "O arquivo {path} excede o limite de 4 GB."
    ArchiveFileTooBig,
    /// `archive.zip.addFailed` — "Não foi possível adicionar {entry}: {error}"
    ArchiveZipAddFailed,
    /// `archive.limit.total` — "O backup excede o limite de 16 GB."
    ArchiveTotalLimit,
    /// `archive.export.noFiles` — "Nenhum arquivo de save foi encontrado nos jogos selecionados."
    ArchiveExportNoFiles,
    /// `archive.manifest.createFailed` — "Não foi possível gerar o manifesto: {error}"
    ArchiveManifestCreateFailed,
    /// `archive.password.incorrect` — "Senha incorreta ou ausente para este backup."
    ArchivePasswordIncorrect,
    /// `archive.password.required` — "Este backup está protegido por senha."
    ArchivePasswordRequired,
    /// `archive.zip.unsupported` — "Formato de ZIP não suportado: {message}"
    ArchiveZipUnsupported,
    /// `archive.manifest.missing` — "O backup não contém um manifest.json válido."
    ArchiveManifestMissing,
    /// `archive.zip.corrupted` — "Backup inválido ou corrompido: {error}"
    ArchiveZipCorrupted,
    /// `archive.manifest.tooLarge` — "O manifest.json do backup é grande demais."
    ArchiveManifestTooLarge,
    /// `archive.manifest.invalid` — "Manifesto do backup inválido: {error}"
    ArchiveImportManifestInvalid,
    /// `archive.format.unknown` — "Este arquivo não é um backup do GameSync."
    ArchiveFormatUnknown,
    /// `archive.version.tooNew` — "Este backup foi criado por uma versão mais nova do GameSync."
    ArchiveVersionTooNew,
    /// `archive.select.none` — "Selecione pelo menos um local para restaurar."
    ArchiveSelectNone,
    /// `archive.limit.totalSafety` — "O backup excede o limite de segurança de 16 GB."
    ArchiveTotalSafetyLimit,
    /// `archive.restore.prepareFailed` — "Não foi possível preparar a restauração: {error}"
    ArchiveRestorePrepareFailed,
    /// `archive.restore.gameMissing` — "O jogo {game} não está instalado ou o local não foi encontrado."
    ArchiveRestoreGameMissing,
    /// `archive.staging.prepareFailed` — "Não foi possível preparar {path}: {error}"
    ArchiveStagingPrepareFailed,
    /// `archive.file.limit` — "Um arquivo do backup excede o limite de 4 GB."
    ArchiveEntryLimit,
    /// `archive.entry.corrupted` — "Arquivo {path} ausente ou corrompido: {error}"
    ArchiveEntryCorrupted,
    /// `archive.entry.sizeMismatch` — "Tamanho inesperado em {path}."
    ArchiveEntrySizeMismatch,
    /// `archive.extract.failed` — "Falha ao extrair {path}: {error}"
    ArchiveExtractFailed,
    /// `archive.entry.tooBig` — "Arquivo {path} maior que o declarado."
    ArchiveEntryTooBig,
    /// `archive.entry.truncated` — "Arquivo {path} truncado no backup."
    ArchiveEntryTruncated,
    /// `archive.integrity.failed` — "Falha de integridade (SHA-256) em {path}."
    ArchiveIntegrityFailed,
    /// `archive.location.empty` — "Local de arquivo sem conteúdo."
    ArchiveLocationEmpty,
    /// `archive.extractPath.invalid` — "Caminho de extração inválido."
    ArchiveExtractPathInvalid,
    /// `archive.restoreFailed` — "Não foi possível restaurar {path}: {error}"
    ArchiveRestoreFailed,

    // ---- Varredura de pastas -------------------------------------------
    /// `folderScan.folderUnavailable` — "A pasta não existe ou não pode ser acessada: {path}"
    FolderScanFolderUnavailable,

    // ---- Scanners ------------------------------------------------------
    /// `scanners.json.invalid` — "JSON inválido: {error}"
    ScannerJsonInvalid,
    /// `scanners.epicManifest.invalid` — "manifesto Epic não é um objeto"
    ScannerEpicManifestInvalid,
    /// `scanners.legendaryList.invalid` — "lista do Legendary não é um objeto"
    ScannerLegendaryListInvalid,
    /// `scanners.manualFolder.notFound` — "Pasta manual não encontrada: {folder}"
    ScannerManualFolderNotFound,

    // ---- VDF -----------------------------------------------------------
    /// `vdf.trailingContent` — "conteúdo inesperado depois do fim do arquivo VDF"
    VdfTrailingContent,
    /// `vdf.trailingBackslash` — "barra invertida no fim do arquivo VDF"
    VdfTrailingBackslash,
    /// `vdf.unexpectedEnd` — "fim inesperado do arquivo VDF"
    VdfUnexpectedEnd,
    /// `vdf.unterminatedString` — "string sem aspas de fechamento no arquivo VDF"
    VdfUnterminatedString,

    // ---- Artes e metadados (metadata.rs) -------------------------------
    /// `artwork.connection.prepareFailed` — "Não foi possível preparar a conexão: {error}"
    ArtworkConnectionPrepareFailed,
    /// `artwork.sgdb.accessFailed` — "Não foi possível acessar a SteamGridDB: {error}"
    ArtworkSgdbAccessFailed,
    /// `artwork.sgdb.invalidResponse` — "Resposta inválida da SteamGridDB: {error}"
    ArtworkSgdbInvalidResponse,
    /// `artwork.sgdb.keyRejected` — "A chave da SteamGridDB foi recusada. Confira a chave nas configurações."
    ArtworkSgdbKeyRejected,
    /// `artwork.sgdb.gameNotFound` — "A SteamGridDB não encontrou esse jogo."
    ArtworkSgdbGameNotFound,
    /// `artwork.sgdb.rateLimited` — "Limite de consultas da SteamGridDB atingido. Aguarde um pouco."
    ArtworkSgdbRateLimited,
    /// `artwork.sgdb.httpError` — "SteamGridDB respondiu com HTTP {status}."
    ArtworkSgdbHttpError,
    /// `artwork.sgdb.invalidJson` — "A resposta da SteamGridDB não é um JSON válido: {error}"
    ArtworkSgdbInvalidJson,
    /// `artwork.unknownError` — "erro desconhecido"
    ArtworkUnknownError,
    /// `artwork.cache.createFailed` — "Não foi possível criar o cache: {error}"
    ArtworkCacheCreateFailed,
    /// `artwork.sgdb.keyMissing` — "Configure sua chave da SteamGridDB nas configurações para buscar capas."
    ArtworkSgdbKeyMissing,
    /// `artwork.sgdb.keyInvalid` — "Essa chave não parece uma chave válida da SteamGridDB."
    ArtworkSgdbKeyInvalid,
    /// `artwork.kind.invalid` — "Tipo de arte inválido."
    ArtworkKindInvalid,
    /// `artwork.steamStore.prepareFailed` — "Não foi possível preparar a busca na Steam: {error}"
    ArtworkSteamStorePrepareFailed,
    /// `artwork.steamStore.searchFailed` — "Falha ao buscar na loja da Steam: {error}"
    ArtworkSteamStoreSearchFailed,
    /// `artwork.steamStore.httpError` — "A loja da Steam respondeu com HTTP {status}."
    ArtworkSteamStoreHttpError,
    /// `artwork.steamStore.invalidResponse` — "Resposta inválida da loja da Steam: {error}"
    ArtworkSteamStoreInvalidResponse,
    /// `artwork.steamStore.invalidJson` — "A loja da Steam não retornou JSON válido: {error}"
    ArtworkSteamStoreInvalidJson,
    /// `artwork.remote.prepareFailed` — "Não foi possível preparar a conexão com {context}: {error}"
    ArtworkRemotePrepareFailed,
    /// `artwork.remote.requestFailed` — "Falha ao consultar {context}: {error}"
    ArtworkRemoteRequestFailed,
    /// `artwork.remote.httpError` — "{context} respondeu com HTTP {status}."
    ArtworkRemoteHttpError,
    /// `artwork.remote.invalidResponse` — "Resposta inválida de {context}: {error}"
    ArtworkRemoteInvalidResponse,
    /// `artwork.gog.productUnavailable` — "O produto não está mais disponível na GOG."
    ArtworkGogProductUnavailable,
    /// `artwork.wikipedia.pageNotFound` — "A página da Wikipedia não foi encontrada."
    ArtworkWikipediaPageNotFound,
    /// `artwork.game.title` — "Jogo"
    ArtworkGameTitle,
    /// `artwork.wikipedia.noCover` — "A Wikipedia não tem uma capa para este jogo."
    ArtworkWikipediaNoCover,
    /// `artwork.search.queryTooShort` — "Digite pelo menos dois caracteres para buscar."
    ArtworkSearchQueryTooShort,
    /// `artwork.steam.subtitle` — "Steam · App {app_id}"
    ArtworkSteamSubtitle,
    /// `artwork.images.prepareFailed` — "Não foi possível preparar a busca de imagens: {error}"
    ArtworkImagesPrepareFailed,
    /// `artwork.images.searchFailed` — "Falha na busca de imagens: {error}"
    ArtworkImagesSearchFailed,
    /// `artwork.images.httpError` — "A busca de imagens respondeu com HTTP {status}."
    ArtworkImagesHttpError,
    /// `artwork.images.readFailed` — "Não foi possível ler a busca de imagens: {error}"
    ArtworkImagesReadFailed,
    /// `artwork.steam.noPublicArt` — "A Steam não tinha artes públicas para este jogo."
    ArtworkSteamNoPublicArt,
    /// `artwork.sgdb.idInvalid` — "Identificador da SteamGridDB inválido."
    ArtworkSgdbIdInvalid,
    /// `artwork.steam.appIdInvalid` — "App ID da Steam inválido."
    ArtworkSteamAppIdInvalid,
    /// `artwork.steam.galleryTitle` — "Steam {app_id}"
    ArtworkSteamGalleryTitle,
    /// `artwork.steam.noPublicArtApp` — "A Steam não tem artes públicas para este app."
    ArtworkSteamNoPublicArtApp,
    /// `artwork.gog.idInvalid` — "Identificador da GOG inválido."
    ArtworkGogIdInvalid,
    /// `artwork.wikipedia.pageInvalid` — "Página da Wikipedia inválida."
    ArtworkWikipediaPageInvalid,
    /// `artwork.youtube.videoInvalid` — "Vídeo do YouTube inválido."
    ArtworkYoutubeVideoInvalid,
    /// `artwork.cache.openFailed` — "Não foi possível abrir o cache: {error}"
    ArtworkCacheOpenFailed,
    /// `artwork.images.noSuitable` — "Nenhuma imagem adequada foi encontrada."
    ArtworkImagesNoSuitable,
    /// `artwork.images.wrongSize` — "As imagens encontradas não têm o tamanho adequado."
    ArtworkImagesWrongSize,
    /// `artwork.youtube.missingKinds` — "O vídeo não tem artes para os tipos que faltam."
    ArtworkYoutubeMissingKinds,
    /// `artwork.source.noArt` — "{source} não tinha artes para este jogo."
    ArtworkSourceNoArt,
    /// `artwork.sgdb.noArt` — "A SteamGridDB não tinha artes para este jogo."
    ArtworkSgdbNoArt,
    /// `artwork.auto.noArtFor` — "{game}: nenhuma arte disponível"
    ArtworkAutoNoArtFor,
    /// `artwork.auto.applied` — "Artes automáticas de {source} aplicadas a {game} ({kinds} tipos)"
    ArtworkAutoApplied,
    /// `artwork.auto.noMatch` — "nenhum jogo correspondente foi encontrado"
    ArtworkAutoNoMatch,
    /// `artwork.auto.notFound` — "Não encontrei artes automáticas para “{game}”. {detail} Tente ajustar o nome ou usar a galeria manual."
    ArtworkAutoNotFound,
    /// `artwork.gameId.invalid` — "Identificador de jogo inválido."
    ArtworkGameIdInvalid,
    /// `artwork.artDir.createFailed` — "Não foi possível criar a pasta de artes: {error}"
    ArtworkDirCreateFailed,
    /// `artwork.image.formatUnsupported` — "Formato de imagem não suportado."
    ArtworkImageFormatUnsupported,
    /// `artwork.url.invalid` — "URL de imagem inválida."
    ArtworkUrlInvalid,
    /// `artwork.url.untrusted` — "A fonte retornou uma URL de imagem não confiável."
    ArtworkUrlUntrusted,
    /// `artwork.image.readFailed` — "Não foi possível ler a imagem: {error}"
    ArtworkImageReadFailed,
    /// `artwork.download.prepareFailed` — "Não foi possível preparar o download: {error}"
    ArtworkDownloadPrepareFailed,
    /// `artwork.download.failed` — "Falha ao baixar a imagem: {error}"
    ArtworkDownloadFailed,
    /// `artwork.image.httpError` — "A imagem respondeu com HTTP {status}."
    ArtworkImageHttpError,
    /// `artwork.image.tooLarge` — "A imagem é maior que o limite de 25 MB."
    ArtworkImageTooLarge,
    /// `artwork.image.invalidDownload` — "O arquivo baixado não é uma imagem PNG, JPEG ou WebP válida."
    ArtworkImageInvalidDownload,
    /// `artwork.image.saveFailed` — "Não foi possível guardar a imagem: {error}"
    ArtworkImageSaveFailed,
    /// `artwork.image.finishFailed` — "Não foi possível concluir a gravação da imagem: {error}"
    ArtworkImageFinishFailed,
    /// `artwork.select.none` — "Escolha pelo menos uma arte para aplicar."
    ArtworkSelectNone,
    /// `artwork.source.invalid` — "Fonte de artes inválida."
    ArtworkSourceInvalid,
    /// `artwork.sgdb.noArtApply` — "A SteamGridDB não tem artes para este jogo."
    ArtworkSgdbNoArtApply,
    /// `artwork.cache.clearFailed` — "Não foi possível limpar o cache: {error}"
    ArtworkCacheClearFailed,

    // ---- Dados do launcher ---------------------------------------------
    /// `launcher.serializeFailed` — "Não foi possível serializar os dados do launcher: {error}"
    LauncherSerializeFailed,
    /// `launcher.writeFailed` — "Não foi possível gravar os dados do launcher: {error}"
    LauncherWriteFailed,
    /// `launcher.steamAppId.change` — "AppID da Steam: {from} -> {to}"
    LauncherSteamAppIdChange,

    // ---- Manifesto Ludusavi --------------------------------------------
    /// `ludusavi.manifest.invalid` — "O manifesto Ludusavi está inválido: {error}"
    LudusaviManifestInvalid,
    /// `ludusavi.manifest.noGames` — "O manifesto Ludusavi não contém jogos."
    LudusaviManifestNoGames,
    /// `ludusavi.manifest.readFailed` — "Não foi possível ler o manifesto em {path}: {error}"
    LudusaviManifestReadFailed,
    /// `ludusavi.path.notWindowsAbsolute` — "O caminho não é absoluto do Windows."
    LudusaviPathNotWindowsAbsolute,

    // ---- Saves ---------------------------------------------------------
    /// `saves.index.readFailed` — "Não foi possível ler o índice de saves: {error}"
    SavesIndexReadFailed,
    /// `saves.index.invalid` — "Índice de saves inválido: {error}"
    SavesIndexInvalid,
    /// `saves.index.serializeFailed` — "Não foi possível serializar o índice: {error}"
    SavesIndexSerializeFailed,
    /// `saves.index.writeFailed` — "Não foi possível escrever {path}: {error}"
    SavesIndexWriteFailed,
    /// `saves.index.saveFailed` — "Não foi possível salvar o índice em {path}: {error}"
    SavesIndexSaveFailed,
    /// `saves.manifestStatus.gameCount` — "Manifesto Ludusavi: {count} jogos"
    SavesManifestStatusGameCount,
    /// `saves.manifestStatus.gameNotFound` — "Jogo não encontrado no manifesto Ludusavi"
    SavesManifestStatusGameNotFound,
    /// `saves.manifestStatus.addFolderHint` — "Você pode adicionar uma pasta de saves manualmente nas configurações do jogo."
    SavesManifestStatusAddFolderHint,
    /// `saves.manifestStatus.updateHint` — "Atualize o manifesto nas configurações de saves."
    SavesManifestStatusUpdateHint,
    /// `saves.manifestStatus.notDownloaded` — "Manifesto Ludusavi ainda não baixado"
    SavesManifestStatusNotDownloaded,
    /// `saves.manifestStatus.downloadHint` — "Abrir as configurações de saves baixa o manifesto automaticamente."
    SavesManifestStatusDownloadHint,
    /// `saves.path.outsideRoot` — "Arquivo fora da pasta de saves: {path}"
    SavesPathOutsideRoot,
    /// `saves.path.invalid` — "O save contém um caminho inválido."
    SavesPathInvalid,
    /// `saves.path.empty` — "Caminho de save vazio."
    SavesPathEmpty,
    /// `saves.versionId.invalid` — "Identificador de versão inválido."
    SavesVersionIdInvalid,
    /// `saves.location.noneSelected` — "Selecione pelo menos um local de save."
    SavesLocationNoneSelected,
    /// `saves.location.gone` — "Os locais selecionados não existem mais."
    SavesLocationsGone,
    /// `saves.snapshot.createFailed` — "Não foi possível criar a versão: {error}"
    SavesSnapshotCreateFailed,
    /// `saves.snapshot.copyFailed` — "Não foi possível copiar {path} para a versão: {error}"
    SavesSnapshotCopyFailed,
    /// `saves.snapshot.noFiles` — "Nenhum arquivo de save foi encontrado nos locais selecionados."
    SavesSnapshotNoFiles,
    /// `saves.snapshot.serializeFailed` — "Não foi possível serializar o snapshot: {error}"
    SavesSnapshotSerializeFailed,
    /// `saves.snapshot.writeFailed` — "Não foi possível gravar o snapshot: {error}"
    SavesSnapshotWriteFailed,
    /// `saves.snapshot.created` — "Snapshot {version} criado para {game} ({files} arquivos, {bytes} bytes)"
    SavesSnapshotCreated,
    /// `saves.launcherFix.unchanged` — "atalho da Steam já estava igual"
    SavesLauncherFixUnchanged,
    /// `saves.launcherFix.recreated` — "atalho da Steam recriado ({game})"
    SavesLauncherFixRecreated,
    /// `saves.launcherFix.failed` — "não foi possível recriar o atalho: {error}"
    SavesLauncherFixFailed,
    /// `saves.launcherFix.noExecutable` — "executável do jogo não encontrado para recriar o atalho"
    SavesLauncherFixNoExecutable,
    /// `saves.version.readFailed` — "Versão não encontrada: {error}"
    SavesVersionReadFailed,
    /// `saves.snapshot.invalid` — "Snapshot inválido: {error}"
    SavesSnapshotInvalid,
    /// `saves.version.otherGame` — "Esta versão pertence a outro jogo."
    SavesVersionOtherGame,
    /// `saves.version.noFiles` — "A versão não contém arquivos para os locais escolhidos."
    SavesVersionNoFiles,
    /// `saves.location.missing` — "O local {location} não existe mais neste computador."
    SavesLocationMissing,
    /// `saves.snapshot.unsafePath` — "O snapshot contém um caminho inseguro."
    SavesSnapshotUnsafePath,
    /// `saves.snapshot.escape` — "O snapshot tentou escrever fora da pasta de saves."
    SavesSnapshotEscape,
    /// `saves.snapshot.fileMissing` — "Arquivo ausente no snapshot: {path}"
    SavesSnapshotFileMissing,
    /// `saves.snapshot.hashInvalid` — "Hash inválido no snapshot: {path}"
    SavesSnapshotHashInvalid,
    /// `saves.restore.failed` — "Falha ao restaurar {path}: {error}"
    SavesRestoreFailed,
    /// `saves.version.restored` — "Versão {version} restaurada para {path} ({files} arquivos)"
    SavesVersionRestored,
    /// `saves.version.notFound` — "Versão não encontrada."
    SavesVersionNotFound,
    /// `saves.version.deleteFailed` — "Não foi possível apagar a versão: {error}"
    SavesVersionDeleteFailed,
    /// `saves.manifest.updateFailed` — "Não foi possível atualizar o manifesto: {error}"
    SavesManifestUpdateFailed,
    /// `saves.manifest.downloadFailed` — "Não foi possível baixar o manifesto: {error}"
    SavesManifestDownloadFailed,
    /// `saves.manifest.readError` — "Falha ao ler o manifesto: {error}"
    SavesManifestReadError,
    /// `saves.manifest.incomplete` — "O manifesto baixado parece incompleto."
    SavesManifestIncomplete,
    /// `saves.manifest.notUtf8` — "O manifesto não está em UTF-8: {error}"
    SavesManifestNotUtf8,
    /// `saves.location.missingPath` — "Esta pasta ou arquivo de save não existe."
    SavesLocationMissingPath,
    /// `saves.location.alreadyAdded` — "Este local já está cadastrado."
    SavesLocationAlreadyAdded,

    // ---- Nuvem (rclone) --------------------------------------------------
    /// `cloud.token.missing` — "O rclone não retornou o token de autorização."
    CloudTokenMissing,
    /// `cloud.token.incomplete` — "Token de autorização incompleto."
    CloudTokenIncomplete,
    /// `cloud.drive.tokenParseFailed` — "Não foi possível interpretar o token do Google Drive: {error}"
    CloudDriveTokenParseFailed,
    /// `cloud.google.noToken` — "O Google não devolveu um token válido."
    CloudGoogleNoToken,
    /// `cloud.rclone.customConfig` — "Remova o caminho de configuração personalizada do rclone para usar a conexão automática."
    CloudRcloneCustomConfig,
    /// `cloud.rclone.notFoundPortable` — "O rclone não foi encontrado. Instale o rclone ou use a versão portátil do GameSync."
    CloudRcloneNotFoundPortable,
    /// `cloud.drive.startFailed` — "Não foi possível iniciar a conexão com o Google Drive: {error}"
    CloudDriveStartFailed,
    /// `cloud.rclone.readAuth` — "Não foi possível ler a autorização do rclone."
    CloudRcloneReadAuth,
    /// `cloud.rclone.followAuth` — "Não foi possível acompanhar a autorização do rclone."
    CloudRcloneFollowAuth,
    /// `cloud.drive.expired` — "A autorização do Google Drive expirou. Tente conectar novamente."
    CloudDriveExpired,
    /// `cloud.google.followAuthFailed` — "Falha ao acompanhar a autorização do Google: {error}"
    CloudGoogleFollowAuthFailed,
    /// `cloud.google.finishAuthFailed` — "Falha ao concluir a autorização do Google: {error}"
    CloudGoogleFinishAuthFailed,
    /// `cloud.drive.notAuthorized` — "O Google Drive não autorizou a conexão. {detail}"
    CloudDriveNotAuthorized,
    /// `cloud.rclone.notFoundSettings` — "O rclone não foi encontrado. Instale o rclone ou informe o caminho nas configurações."
    CloudRcloneNotFoundSettings,
    /// `cloud.rclone.tempConfigFailed` — "Não foi possível preparar a configuração temporária do rclone: {error}"
    CloudRcloneTempConfigFailed,
    /// `cloud.rclone.runFailed` — "Não foi possível executar o rclone: {error}"
    CloudRcloneRunFailed,
    /// `cloud.rclone.notFoundRestart` — "rclone não encontrado. Instale o rclone e reinicie o GameSync."
    CloudRcloneNotFoundRestart,
    /// `cloud.status.ready` — "Pronto para sincronizar."
    CloudStatusReady,
    /// `cloud.status.rcloneAvailable` — "rclone disponível."
    CloudStatusRcloneAvailable,
    /// `cloud.disabled` — "Ative a sincronização na nuvem nas configurações."
    CloudDisabled,
    /// `cloud.conflict.newer` — "Conflito: existe uma versão mais recente na nuvem. Baixe ou force o envio."
    CloudConflictNewer,
    /// `cloud.version.localMissing` — "A versão local não foi encontrada."
    CloudVersionLocalMissing,
    /// `cloud.version.remoteInvalid` — "Versão remota inválida."
    CloudVersionRemoteInvalid,
    /// `cloud.version.alreadyLocal` — "Esta versão já existe localmente."
    CloudVersionAlreadyLocal,
    /// `cloud.version.otherGame` — "A versão baixada pertence a outro jogo."
    CloudVersionOtherGame,
    /// `cloud.credentials.hint` — "Cole o conteúdo do rclone.conf; ele fica no cofre do sistema e nunca é gravado no config.json."
    CloudCredentialsHint,
    /// `cloud.config.localMissing` — "A configuração local ainda não existe."
    CloudConfigLocalMissing,
    /// `cloud.config.pushed` — "Configuração enviada para o Drive."
    CloudConfigPushed,
    /// `cloud.config.notOnDrive` — "Ainda não há configuração no Drive."
    CloudConfigNotOnDrive,
    /// `cloud.config.readDownloadedFailed` — "Não foi possível ler a configuração baixada: {error}"
    CloudConfigReadDownloadedFailed,
    /// `cloud.config.driveInvalid` — "A configuração no Drive está inválida: {error}"
    CloudConfigDriveInvalid,
    /// `cloud.config.localNewest` — "A configuração local já é a mais nova."
    CloudConfigLocalNewest,
    /// `cloud.config.applied` — "Configuração do Drive aplicada neste computador."
    CloudConfigApplied,
    /// `cloud.backupAll.configError` — "configuração (Drive): {error}"
    CloudBackupAllConfigError,

    // ---- Cofre do sistema (security.rs) ----------------------------------
    /// `security.vault.accessFailed` — "Não foi possível acessar o cofre do sistema: {error}"
    SecurityVaultAccessFailed,
    /// `security.vault.storeFailed` — "Não foi possível guardar a credencial no cofre: {error}"
    SecurityVaultStoreFailed,
    /// `security.vault.readFailed` — "Não foi possível ler a credencial do cofre: {error}"
    SecurityVaultReadFailed,
    /// `security.vault.deleteFailed` — "Não foi possível remover a credencial do cofre: {error}"
    SecurityVaultDeleteFailed,
    /// `security.sgdbKey.invalid` — "A chave da SteamGridDB parece inválida."
    SecuritySgdbKeyInvalid,

    // ---- Atalhos da Steam (steam_shortcuts.rs) ----------------------------
    /// `steam.bin.unterminatedString` — "String binária sem terminador."
    SteamBinUnterminatedString,
    /// `steam.bin.notUtf8` — "String binária não é UTF-8 válida."
    SteamBinNotUtf8,
    /// `steam.bin.truncatedInt` — "Inteiro truncado no arquivo binário."
    SteamBinTruncatedInt,
    /// `steam.bin.nestedTooDeep` — "Bloco binário aninhado demais."
    SteamBinNestedTooDeep,
    /// `steam.bin.unknownType` — "Tipo binário desconhecido 0x{byte}."
    SteamBinUnknownType,
    /// `steam.bin.noEndMarker` — "Arquivo binário sem marcador de fim."
    SteamBinNoEndMarker,
    /// `steam.bin.nullByte` — "Texto contém byte nulo."
    SteamBinNullByte,
    /// `steam.proton.compatToolMissing` — "CompatToolMapping não existe no config.vdf."
    SteamCompatToolMissing,
    /// `steam.proton.compatToolInvalid` — "CompatToolMapping inválido."
    SteamCompatToolInvalid,
    /// `steam.dir.createFailed` — "Não foi possível criar a pasta da Steam: {error}"
    SteamDirCreateFailed,
    /// `steam.shortcuts.writeFailed` — "Não foi possível gravar o shortcuts.vdf: {error}"
    SteamShortcutsWriteFailed,
    /// `steam.shortcuts.finishFailed` — "Não foi possível concluir o shortcuts.vdf: {error}"
    SteamShortcutsFinishFailed,
    /// `steam.config.vdfMissing` — "config.vdf da Steam não foi encontrado."
    SteamConfigMissing,
    /// `steam.config.readFailed` — "Não foi possível ler o config.vdf: {error}"
    SteamConfigReadFailed,
    /// `steam.shortcut.missing` — "Esse jogo ainda não tem atalho na Steam."
    SteamShortcutMissing,
    /// `steam.install.notFound` — "A instalação da Steam não foi encontrada. Informe o caminho nas configurações."
    SteamInstallNotFound,
    /// `steam.profile.notFound` — "Nenhum perfil da Steam foi encontrado."
    SteamProfileNotFound,
    /// `steam.shortcuts.readFailed` — "Não foi possível ler o shortcuts.vdf: {error}"
    SteamShortcutsReadFailed,
    /// `steam.shortcuts.invalid` — "shortcuts.vdf inválido: {error}"
    SteamShortcutsInvalid,
    /// `steam.close.requestFailedExitMenu` — "Não foi possível pedir para a Steam fechar: {error}. Feche pelo menu Steam → Sair."
    SteamCloseRequestFailedExitMenu,
    /// `steam.close.requestFailed` — "Não foi possível pedir para a Steam fechar: {error}"
    SteamCloseRequestFailed,
    /// `steam.executable.notFoundAt` — "Não encontrei a Steam em {path}."
    SteamExeNotFoundAt,
    /// `steam.open.failed` — "Não foi possível abrir a Steam: {error}"
    SteamOpenFailed,
    /// `steam.install.notFoundShort` — "Não encontrei a instalação da Steam."
    SteamInstallNotFoundShort,
    /// `steam.close.timeout` — "A Steam não fechou em 30 segundos. Feche pelo menu Steam → Sair e abra de novo."
    SteamCloseTimeout,
    /// `steam.executable.missing` — "O executável {path} não existe neste computador."
    SteamExeMissing,
    /// `steam.shortcut.recreated` — "Atalho da Steam de {game} recriado a partir dos dados do launcher."
    SteamShortcutRecreated,
    /// `steam.games.noneSelected` — "Nenhum jogo foi selecionado."
    SteamGamesNoneSelected,
    /// `steam.executable.missingForGame` — "Executável não encontrado para {game}; atalho ignorado."
    SteamExeMissingForGame,
    /// `steam.shortcuts.updated` — "Atalhos Steam atualizados: {added} adicionados, {updated} atualizados, {skipped} ignorados."
    SteamShortcutsUpdated,
    /// `steam.shortcuts.noneOwned` — "Nenhum atalho pertencente ao GameSync foi encontrado para os jogos selecionados."
    SteamShortcutsNoneOwned,
    /// `steam.shortcuts.noneAtAll` — "A Steam não tem atalhos criados pelo GameSync."
    SteamShortcutsNoneAtAll,
    /// `cloud.backup.gameFailed` — "Falha no jogo {game}: {error}"
    CloudBackupGameFailed,
    /// `cloud.backup.gameFailedDrive` — "Falha no envio de {game} (Drive): {error}"
    CloudBackupGameFailedDrive,

    /// `cloud.rclone.failed` — "O rclone falhou: {detail}"
    CloudRcloneFailed,
    /// `cloud.remote.missing` — "Configure o remote do rclone, por exemplo gdrive:."
    CloudRemoteMissing,
    /// `cloud.remote.invalid` — "O remote precisa incluir o nome configurado no rclone (ex.: gdrive:)."
    CloudRemoteInvalid,
    /// `cloud.drive.portBusy` — "Outro programa está usando a porta {port}, que o Google exige para o login. Feche esse programa (ou reinicie o computador) e tente de novo."
    CloudPortBusy,
    /// `cloud.google.rateLimited` — "O Google bloqueou temporariamente o login automático (erro 403: rate_limit_exceeded). Esse limite é do aplicativo público usado pelo rclone, não da sua conta. Aguarde algumas horas e tente de novo. Em Avançado, você também pode usar uma configuração própria do rclone se já tiver uma."
    CloudRateLimited,
    /// `cloud.credentials.missing` — "Nenhuma credencial da nuvem está guardada. Conecte o Google Drive ou importe uma configuração do rclone."
    CloudCredentialsMissing,

    // ---- VDF (resto das mensagens) -------------------------------------
    /// `vdf.unexpectedClose` — "fechamento VDF inesperado"
    UnexpectedVdfClose,
    /// `vdf.keyWithoutName` — "chave VDF sem nome"
    VdfKeyWithoutName,
    /// `vdf.unclosedBlock` — "bloco VDF sem fechamento"
    VdfUnclosedBlock,

    // ---- Scanners (avisos de arquivo ignorado) -------------------------
    /// `scanners.epicManifest.skipped` — "Manifesto Epic ignorado ({path}): {error}"
    ScannerEpicManifestSkipped,
    /// `scanners.legendaryList.skipped` — "Lista do Legendary ignorada ({path}): {error}"
    ScannerLegendarySkipped,
    /// `scanners.heroicCache.skipped` — "Cache do Heroic ignorado ({path}): {error}"
    ScannerHeroicSkipped,
}

impl Msg {
    /// Chave estável da mensagem, no estilo das chaves do frontend.
    pub fn key(self) -> &'static str {
        match self {
            Msg::GameInvalid => "commands.game.invalid",
            Msg::ScanInterrupted => "commands.scan.interrupted",
            Msg::FoldersNoneSelected => "commands.folders.noneSelected",
            Msg::FoldersUnreadable => "commands.folders.unreadable",
            Msg::ArtworkNoCover => "commands.artwork.noCover",
            Msg::GamesNoneSelected => "commands.games.noneSelected",
            Msg::GamesNotFound => "commands.games.notFound",
            Msg::SteamPathMissing => "commands.steam.pathMissing",
            Msg::SteamProtonToolInvalid => "commands.steam.protonToolInvalid",
            Msg::GameNotFound => "commands.game.notFound",
            Msg::CloudProviderInvalid => "commands.cloud.providerInvalid",
            Msg::CloudRemoteTraversal => "commands.cloud.remoteTraversal",
            Msg::DriveConnectInterrupted => "commands.drive.connectInterrupted",
            Msg::DriveConnectRequiredPush => "commands.drive.connectRequiredPush",
            Msg::ConfigPushInterrupted => "commands.config.pushInterrupted",
            Msg::DriveConnectRequiredPull => "commands.drive.connectRequiredPull",
            Msg::ConfigPullInterrupted => "commands.config.pullInterrupted",
            Msg::BackupInterrupted => "commands.backup.interrupted",
            Msg::RcloneConfigTooLarge => "commands.rclone.configTooLarge",
            Msg::RcloneConfigInvalid => "commands.rclone.configInvalid",
            Msg::BackupPasswordTooShort => "commands.backup.passwordTooShort",
            Msg::BackupDestinationMissing => "commands.backup.destinationMissing",
            Msg::BackupLocationMissing => "commands.backup.locationMissing",
            Msg::BackupGameNotInstalled => "commands.backup.gameNotInstalled",
            Msg::BackupSafetyBackupFailed => "commands.backup.safetyBackupFailed",
            Msg::BackupImported => "commands.backup.imported",
            Msg::ConfigReadFailed => "config.readFailed",
            Msg::ConfigInvalid => "config.invalid",
            Msg::ConfigDirCreateFailed => "config.dirCreateFailed",
            Msg::ConfigSerializeFailed => "config.serializeFailed",
            Msg::ConfigWriteFailed => "config.writeFailed",
            Msg::ConfigFinishWriteFailed => "config.finishWriteFailed",
            Msg::PathsCreateDirFailed => "paths.createDirFailed",
            Msg::PathsConfigDirFailed => "paths.configDirFailed",
            Msg::PathsDataDirFailed => "paths.dataDirFailed",
            Msg::PathsCacheUnavailable => "paths.cacheUnavailable",
            Msg::IoReadFailed => "saves.io.readFailed",
            Msg::IoOpenFailed => "saves.io.openFailed",
            Msg::IoWriteFailed => "saves.io.writeFailed",
            Msg::IoReadError => "saves.io.readError",
            Msg::ManifestWriteFailed => "saves.manifest.writeFailed",
            Msg::ManifestReadFailed => "saves.manifest.readFailed",
            Msg::SaveFileUnnamed => "saves.saveFile.unnamed",
            Msg::ArchivePathEmpty => "archive.path.empty",
            Msg::ArchivePathAbsolute => "archive.path.absolute",
            Msg::ArchivePathTraversal => "archive.path.traversal",
            Msg::ArchiveSaveOutsideFolder => "archive.save.outsideFolder",
            Msg::ArchiveFileReadFailed => "archive.file.readFailed",
            Msg::ArchiveFileLimit => "archive.limit.file",
            Msg::ArchiveWriteFailed => "archive.writeFailed",
            Msg::ArchiveExportNoGames => "archive.export.noGames",
            Msg::ArchiveZipFinishFailed => "archive.zip.finishFailed",
            Msg::ArchiveZipCreateFailed => "archive.zip.createFailed",
            Msg::ArchiveFilesLimit => "archive.limit.files",
            Msg::ArchiveFileTooBig => "archive.file.tooBig",
            Msg::ArchiveZipAddFailed => "archive.zip.addFailed",
            Msg::ArchiveTotalLimit => "archive.limit.total",
            Msg::ArchiveExportNoFiles => "archive.export.noFiles",
            Msg::ArchiveManifestCreateFailed => "archive.manifest.createFailed",
            Msg::ArchivePasswordIncorrect => "archive.password.incorrect",
            Msg::ArchivePasswordRequired => "archive.password.required",
            Msg::ArchiveZipUnsupported => "archive.zip.unsupported",
            Msg::ArchiveManifestMissing => "archive.manifest.missing",
            Msg::ArchiveZipCorrupted => "archive.zip.corrupted",
            Msg::ArchiveManifestTooLarge => "archive.manifest.tooLarge",
            Msg::ArchiveImportManifestInvalid => "archive.manifest.invalid",
            Msg::ArchiveFormatUnknown => "archive.format.unknown",
            Msg::ArchiveVersionTooNew => "archive.version.tooNew",
            Msg::ArchiveSelectNone => "archive.select.none",
            Msg::ArchiveTotalSafetyLimit => "archive.limit.totalSafety",
            Msg::ArchiveRestorePrepareFailed => "archive.restore.prepareFailed",
            Msg::ArchiveRestoreGameMissing => "archive.restore.gameMissing",
            Msg::ArchiveStagingPrepareFailed => "archive.staging.prepareFailed",
            Msg::ArchiveEntryLimit => "archive.file.limit",
            Msg::ArchiveEntryCorrupted => "archive.entry.corrupted",
            Msg::ArchiveEntrySizeMismatch => "archive.entry.sizeMismatch",
            Msg::ArchiveExtractFailed => "archive.extract.failed",
            Msg::ArchiveEntryTooBig => "archive.entry.tooBig",
            Msg::ArchiveEntryTruncated => "archive.entry.truncated",
            Msg::ArchiveIntegrityFailed => "archive.integrity.failed",
            Msg::ArchiveLocationEmpty => "archive.location.empty",
            Msg::ArchiveExtractPathInvalid => "archive.extractPath.invalid",
            Msg::ArchiveRestoreFailed => "archive.restoreFailed",
            Msg::FolderScanFolderUnavailable => "folderScan.folderUnavailable",
            Msg::ScannerJsonInvalid => "scanners.json.invalid",
            Msg::ScannerEpicManifestInvalid => "scanners.epicManifest.invalid",
            Msg::ScannerLegendaryListInvalid => "scanners.legendaryList.invalid",
            Msg::ScannerManualFolderNotFound => "scanners.manualFolder.notFound",
            Msg::VdfTrailingContent => "vdf.trailingContent",
            Msg::VdfTrailingBackslash => "vdf.trailingBackslash",
            Msg::VdfUnexpectedEnd => "vdf.unexpectedEnd",
            Msg::VdfUnterminatedString => "vdf.unterminatedString",
            Msg::ArtworkConnectionPrepareFailed => "artwork.connection.prepareFailed",
            Msg::ArtworkSgdbAccessFailed => "artwork.sgdb.accessFailed",
            Msg::ArtworkSgdbInvalidResponse => "artwork.sgdb.invalidResponse",
            Msg::ArtworkSgdbKeyRejected => "artwork.sgdb.keyRejected",
            Msg::ArtworkSgdbGameNotFound => "artwork.sgdb.gameNotFound",
            Msg::ArtworkSgdbRateLimited => "artwork.sgdb.rateLimited",
            Msg::ArtworkSgdbHttpError => "artwork.sgdb.httpError",
            Msg::ArtworkSgdbInvalidJson => "artwork.sgdb.invalidJson",
            Msg::ArtworkUnknownError => "artwork.unknownError",
            Msg::ArtworkCacheCreateFailed => "artwork.cache.createFailed",
            Msg::ArtworkSgdbKeyMissing => "artwork.sgdb.keyMissing",
            Msg::ArtworkSgdbKeyInvalid => "artwork.sgdb.keyInvalid",
            Msg::ArtworkKindInvalid => "artwork.kind.invalid",
            Msg::ArtworkSteamStorePrepareFailed => "artwork.steamStore.prepareFailed",
            Msg::ArtworkSteamStoreSearchFailed => "artwork.steamStore.searchFailed",
            Msg::ArtworkSteamStoreHttpError => "artwork.steamStore.httpError",
            Msg::ArtworkSteamStoreInvalidResponse => "artwork.steamStore.invalidResponse",
            Msg::ArtworkSteamStoreInvalidJson => "artwork.steamStore.invalidJson",
            Msg::ArtworkRemotePrepareFailed => "artwork.remote.prepareFailed",
            Msg::ArtworkRemoteRequestFailed => "artwork.remote.requestFailed",
            Msg::ArtworkRemoteHttpError => "artwork.remote.httpError",
            Msg::ArtworkRemoteInvalidResponse => "artwork.remote.invalidResponse",
            Msg::ArtworkGogProductUnavailable => "artwork.gog.productUnavailable",
            Msg::ArtworkWikipediaPageNotFound => "artwork.wikipedia.pageNotFound",
            Msg::ArtworkGameTitle => "artwork.game.title",
            Msg::ArtworkWikipediaNoCover => "artwork.wikipedia.noCover",
            Msg::ArtworkSearchQueryTooShort => "artwork.search.queryTooShort",
            Msg::ArtworkSteamSubtitle => "artwork.steam.subtitle",
            Msg::ArtworkImagesPrepareFailed => "artwork.images.prepareFailed",
            Msg::ArtworkImagesSearchFailed => "artwork.images.searchFailed",
            Msg::ArtworkImagesHttpError => "artwork.images.httpError",
            Msg::ArtworkImagesReadFailed => "artwork.images.readFailed",
            Msg::ArtworkSteamNoPublicArt => "artwork.steam.noPublicArt",
            Msg::ArtworkSgdbIdInvalid => "artwork.sgdb.idInvalid",
            Msg::ArtworkSteamAppIdInvalid => "artwork.steam.appIdInvalid",
            Msg::ArtworkSteamGalleryTitle => "artwork.steam.galleryTitle",
            Msg::ArtworkSteamNoPublicArtApp => "artwork.steam.noPublicArtApp",
            Msg::ArtworkGogIdInvalid => "artwork.gog.idInvalid",
            Msg::ArtworkWikipediaPageInvalid => "artwork.wikipedia.pageInvalid",
            Msg::ArtworkYoutubeVideoInvalid => "artwork.youtube.videoInvalid",
            Msg::ArtworkCacheOpenFailed => "artwork.cache.openFailed",
            Msg::ArtworkImagesNoSuitable => "artwork.images.noSuitable",
            Msg::ArtworkImagesWrongSize => "artwork.images.wrongSize",
            Msg::ArtworkYoutubeMissingKinds => "artwork.youtube.missingKinds",
            Msg::ArtworkSourceNoArt => "artwork.source.noArt",
            Msg::ArtworkSgdbNoArt => "artwork.sgdb.noArt",
            Msg::ArtworkAutoNoArtFor => "artwork.auto.noArtFor",
            Msg::ArtworkAutoApplied => "artwork.auto.applied",
            Msg::ArtworkAutoNoMatch => "artwork.auto.noMatch",
            Msg::ArtworkAutoNotFound => "artwork.auto.notFound",
            Msg::ArtworkGameIdInvalid => "artwork.gameId.invalid",
            Msg::ArtworkDirCreateFailed => "artwork.artDir.createFailed",
            Msg::ArtworkImageFormatUnsupported => "artwork.image.formatUnsupported",
            Msg::ArtworkUrlInvalid => "artwork.url.invalid",
            Msg::ArtworkUrlUntrusted => "artwork.url.untrusted",
            Msg::ArtworkImageReadFailed => "artwork.image.readFailed",
            Msg::ArtworkDownloadPrepareFailed => "artwork.download.prepareFailed",
            Msg::ArtworkDownloadFailed => "artwork.download.failed",
            Msg::ArtworkImageHttpError => "artwork.image.httpError",
            Msg::ArtworkImageTooLarge => "artwork.image.tooLarge",
            Msg::ArtworkImageInvalidDownload => "artwork.image.invalidDownload",
            Msg::ArtworkImageSaveFailed => "artwork.image.saveFailed",
            Msg::ArtworkImageFinishFailed => "artwork.image.finishFailed",
            Msg::ArtworkSelectNone => "artwork.select.none",
            Msg::ArtworkSourceInvalid => "artwork.source.invalid",
            Msg::ArtworkSgdbNoArtApply => "artwork.sgdb.noArtApply",
            Msg::ArtworkCacheClearFailed => "artwork.cache.clearFailed",
            Msg::LauncherSerializeFailed => "launcher.serializeFailed",
            Msg::LauncherWriteFailed => "launcher.writeFailed",
            Msg::LauncherSteamAppIdChange => "launcher.steamAppId.change",
            Msg::LudusaviManifestInvalid => "ludusavi.manifest.invalid",
            Msg::LudusaviManifestNoGames => "ludusavi.manifest.noGames",
            Msg::LudusaviManifestReadFailed => "ludusavi.manifest.readFailed",
            Msg::LudusaviPathNotWindowsAbsolute => "ludusavi.path.notWindowsAbsolute",
            Msg::SavesIndexReadFailed => "saves.index.readFailed",
            Msg::SavesIndexInvalid => "saves.index.invalid",
            Msg::SavesIndexSerializeFailed => "saves.index.serializeFailed",
            Msg::SavesIndexWriteFailed => "saves.index.writeFailed",
            Msg::SavesIndexSaveFailed => "saves.index.saveFailed",
            Msg::SavesManifestStatusGameCount => "saves.manifestStatus.gameCount",
            Msg::SavesManifestStatusGameNotFound => "saves.manifestStatus.gameNotFound",
            Msg::SavesManifestStatusAddFolderHint => "saves.manifestStatus.addFolderHint",
            Msg::SavesManifestStatusUpdateHint => "saves.manifestStatus.updateHint",
            Msg::SavesManifestStatusNotDownloaded => "saves.manifestStatus.notDownloaded",
            Msg::SavesManifestStatusDownloadHint => "saves.manifestStatus.downloadHint",
            Msg::SavesPathOutsideRoot => "saves.path.outsideRoot",
            Msg::SavesPathInvalid => "saves.path.invalid",
            Msg::SavesPathEmpty => "saves.path.empty",
            Msg::SavesVersionIdInvalid => "saves.versionId.invalid",
            Msg::SavesLocationNoneSelected => "saves.location.noneSelected",
            Msg::SavesLocationsGone => "saves.location.gone",
            Msg::SavesSnapshotCreateFailed => "saves.snapshot.createFailed",
            Msg::SavesSnapshotCopyFailed => "saves.snapshot.copyFailed",
            Msg::SavesSnapshotNoFiles => "saves.snapshot.noFiles",
            Msg::SavesSnapshotSerializeFailed => "saves.snapshot.serializeFailed",
            Msg::SavesSnapshotWriteFailed => "saves.snapshot.writeFailed",
            Msg::SavesSnapshotCreated => "saves.snapshot.created",
            Msg::SavesLauncherFixUnchanged => "saves.launcherFix.unchanged",
            Msg::SavesLauncherFixRecreated => "saves.launcherFix.recreated",
            Msg::SavesLauncherFixFailed => "saves.launcherFix.failed",
            Msg::SavesLauncherFixNoExecutable => "saves.launcherFix.noExecutable",
            Msg::SavesVersionReadFailed => "saves.version.readFailed",
            Msg::SavesSnapshotInvalid => "saves.snapshot.invalid",
            Msg::SavesVersionOtherGame => "saves.version.otherGame",
            Msg::SavesVersionNoFiles => "saves.version.noFiles",
            Msg::SavesLocationMissing => "saves.location.missing",
            Msg::SavesSnapshotUnsafePath => "saves.snapshot.unsafePath",
            Msg::SavesSnapshotEscape => "saves.snapshot.escape",
            Msg::SavesSnapshotFileMissing => "saves.snapshot.fileMissing",
            Msg::SavesSnapshotHashInvalid => "saves.snapshot.hashInvalid",
            Msg::SavesRestoreFailed => "saves.restore.failed",
            Msg::SavesVersionRestored => "saves.version.restored",
            Msg::SavesVersionNotFound => "saves.version.notFound",
            Msg::SavesVersionDeleteFailed => "saves.version.deleteFailed",
            Msg::SavesManifestUpdateFailed => "saves.manifest.updateFailed",
            Msg::SavesManifestDownloadFailed => "saves.manifest.downloadFailed",
            Msg::SavesManifestReadError => "saves.manifest.readError",
            Msg::SavesManifestIncomplete => "saves.manifest.incomplete",
            Msg::SavesManifestNotUtf8 => "saves.manifest.notUtf8",
            Msg::SavesLocationMissingPath => "saves.location.missingPath",
            Msg::SavesLocationAlreadyAdded => "saves.location.alreadyAdded",
            Msg::CloudTokenMissing => "cloud.token.missing",
            Msg::CloudTokenIncomplete => "cloud.token.incomplete",
            Msg::CloudDriveTokenParseFailed => "cloud.drive.tokenParseFailed",
            Msg::CloudGoogleNoToken => "cloud.google.noToken",
            Msg::CloudRcloneCustomConfig => "cloud.rclone.customConfig",
            Msg::CloudRcloneNotFoundPortable => "cloud.rclone.notFoundPortable",
            Msg::CloudDriveStartFailed => "cloud.drive.startFailed",
            Msg::CloudRcloneReadAuth => "cloud.rclone.readAuth",
            Msg::CloudRcloneFollowAuth => "cloud.rclone.followAuth",
            Msg::CloudDriveExpired => "cloud.drive.expired",
            Msg::CloudGoogleFollowAuthFailed => "cloud.google.followAuthFailed",
            Msg::CloudGoogleFinishAuthFailed => "cloud.google.finishAuthFailed",
            Msg::CloudDriveNotAuthorized => "cloud.drive.notAuthorized",
            Msg::CloudRcloneNotFoundSettings => "cloud.rclone.notFoundSettings",
            Msg::CloudRemoteMissing => "cloud.remote.missing",
            Msg::CloudRemoteInvalid => "cloud.remote.invalid",
            Msg::CloudPortBusy => "cloud.drive.portBusy",
            Msg::CloudRateLimited => "cloud.google.rateLimited",
            Msg::CloudCredentialsMissing => "cloud.credentials.missing",
            Msg::CloudRcloneFailed => "cloud.rclone.failed",
            Msg::CloudRcloneTempConfigFailed => "cloud.rclone.tempConfigFailed",
            Msg::CloudRcloneRunFailed => "cloud.rclone.runFailed",
            Msg::CloudRcloneNotFoundRestart => "cloud.rclone.notFoundRestart",
            Msg::CloudBackupGameFailed => "cloud.backup.gameFailed",
            Msg::CloudBackupGameFailedDrive => "cloud.backup.gameFailedDrive",
            Msg::CloudStatusReady => "cloud.status.ready",
            Msg::CloudStatusRcloneAvailable => "cloud.status.rcloneAvailable",
            Msg::CloudDisabled => "cloud.disabled",
            Msg::CloudConflictNewer => "cloud.conflict.newer",
            Msg::CloudVersionLocalMissing => "cloud.version.localMissing",
            Msg::CloudVersionRemoteInvalid => "cloud.version.remoteInvalid",
            Msg::CloudVersionAlreadyLocal => "cloud.version.alreadyLocal",
            Msg::CloudVersionOtherGame => "cloud.version.otherGame",
            Msg::CloudCredentialsHint => "cloud.credentials.hint",
            Msg::CloudConfigLocalMissing => "cloud.config.localMissing",
            Msg::CloudConfigPushed => "cloud.config.pushed",
            Msg::CloudConfigNotOnDrive => "cloud.config.notOnDrive",
            Msg::CloudConfigReadDownloadedFailed => "cloud.config.readDownloadedFailed",
            Msg::CloudConfigDriveInvalid => "cloud.config.driveInvalid",
            Msg::CloudConfigLocalNewest => "cloud.config.localNewest",
            Msg::CloudConfigApplied => "cloud.config.applied",
            Msg::CloudBackupAllConfigError => "cloud.backupAll.configError",
            Msg::SecurityVaultAccessFailed => "security.vault.accessFailed",
            Msg::SecurityVaultStoreFailed => "security.vault.storeFailed",
            Msg::SecurityVaultReadFailed => "security.vault.readFailed",
            Msg::SecurityVaultDeleteFailed => "security.vault.deleteFailed",
            Msg::SecuritySgdbKeyInvalid => "security.sgdbKey.invalid",
            Msg::SteamBinUnterminatedString => "steam.bin.unterminatedString",
            Msg::SteamBinNotUtf8 => "steam.bin.notUtf8",
            Msg::SteamBinTruncatedInt => "steam.bin.truncatedInt",
            Msg::SteamBinNestedTooDeep => "steam.bin.nestedTooDeep",
            Msg::SteamBinUnknownType => "steam.bin.unknownType",
            Msg::SteamBinNoEndMarker => "steam.bin.noEndMarker",
            Msg::SteamBinNullByte => "steam.bin.nullByte",
            Msg::SteamCompatToolMissing => "steam.proton.compatToolMissing",
            Msg::SteamCompatToolInvalid => "steam.proton.compatToolInvalid",
            Msg::SteamDirCreateFailed => "steam.dir.createFailed",
            Msg::SteamShortcutsWriteFailed => "steam.shortcuts.writeFailed",
            Msg::SteamShortcutsFinishFailed => "steam.shortcuts.finishFailed",
            Msg::SteamConfigMissing => "steam.config.vdfMissing",
            Msg::SteamConfigReadFailed => "steam.config.readFailed",
            Msg::SteamShortcutMissing => "steam.shortcut.missing",
            Msg::SteamInstallNotFound => "steam.install.notFound",
            Msg::SteamProfileNotFound => "steam.profile.notFound",
            Msg::SteamShortcutsReadFailed => "steam.shortcuts.readFailed",
            Msg::SteamShortcutsInvalid => "steam.shortcuts.invalid",
            Msg::SteamCloseRequestFailedExitMenu => "steam.close.requestFailedExitMenu",
            Msg::SteamCloseRequestFailed => "steam.close.requestFailed",
            Msg::SteamExeNotFoundAt => "steam.executable.notFoundAt",
            Msg::SteamOpenFailed => "steam.open.failed",
            Msg::SteamInstallNotFoundShort => "steam.install.notFoundShort",
            Msg::SteamCloseTimeout => "steam.close.timeout",
            Msg::SteamExeMissing => "steam.executable.missing",
            Msg::SteamShortcutRecreated => "steam.shortcut.recreated",
            Msg::SteamGamesNoneSelected => "steam.games.noneSelected",
            Msg::SteamExeMissingForGame => "steam.executable.missingForGame",
            Msg::SteamShortcutsUpdated => "steam.shortcuts.updated",
            Msg::SteamShortcutsNoneOwned => "steam.shortcuts.noneOwned",
            Msg::SteamShortcutsNoneAtAll => "steam.shortcuts.noneAtAll",
            Msg::UnexpectedVdfClose => "vdf.unexpectedClose",
            Msg::VdfKeyWithoutName => "vdf.keyWithoutName",
            Msg::VdfUnclosedBlock => "vdf.unclosedBlock",
            Msg::ScannerEpicManifestSkipped => "scanners.epicManifest.skipped",
            Msg::ScannerLegendarySkipped => "scanners.legendaryList.skipped",
            Msg::ScannerHeroicSkipped => "scanners.heroicCache.skipped",
        }
    }

    /// Todas as mensagens do catálogo. Usado pelos testes (toda chave existe nos
    /// três idiomas) e pela checagem de argumentos.
    pub fn all() -> impl Iterator<Item = Msg> {
        ALL_MESSAGES.iter().copied()
    }

    /// Texto da mensagem no idioma pedido, ainda com os `{placeholder}`.
    pub fn template(self, locale: Locale) -> &'static str {
        let table = match locale {
            Locale::PtBr => &PT_BR,
            Locale::En => &EN,
            Locale::Es => &ES,
        };
        table[self as usize]
    }
}

/// Traduz `msg` com os argumentos `args` (`("error", valor)`…).
///
/// Os `{}` do texto viram os valores informados: `{error}` recebe o valor de
/// `("error", …)`. O mesmo formato do `format!`, mas com nomes — dá para usar
/// direto como handler de `map_err`:
///
/// ```ignore
/// fs::read_to_string(&path)
///     .map_err(i18n::t_args(Msg::ConfigReadFailed, [("error", &error.to_string())]))?;
/// ```
///
/// Argumento sobrando é ignorado; argumento faltando entra em pânico no build
/// de debug (e falha no teste que cobre a mensagem) em vez de mostrar
/// `{error}` cru na tela.
pub fn t(msg: Msg, args: &[(&str, &str)]) -> String {
    render(msg, current(), args)
}

/// Igual a [`t`], mas aceita qualquer [`std::fmt::Display`] nos valores — é o
/// formato usado no código, porque lá quase sempre se tem um caminho ou um erro,
/// não um `&str`. A macro monta os pares `("nome", valor_formatado)` e os
/// empresta para [`t`] enquanto a mensagem é montada.
///
/// ```
/// map_err(|error| i18n::t_with(Msg::ConfigReadFailed, i18n::args![
///     "path" => path.display(),
///     "error" => error,
/// ]))
/// ```
pub fn t_with(msg: Msg, args: Args) -> String {
    t(msg, &args.pairs())
}

/// Pares nome/valor já formatados, criados por [`args`].
pub struct Args {
    values: Vec<String>,
    names: Vec<&'static str>,
}

impl Args {
    /// Usada pela macro [`args`]; não precisa ser chamada à mão.
    pub fn new(names: Vec<&'static str>, values: Vec<String>) -> Self {
        Self { names, values }
    }

    fn pairs(&self) -> Vec<(&'static str, &str)> {
        self.names
            .iter()
            .copied()
            .zip(self.values.iter().map(String::as_str))
            .collect()
    }
}

/// Monta os argumentos de [`t_with`] (ou de [`t`] com `&args.pairs()`).
#[macro_export]
macro_rules! args {
    ($($name:literal => $value:expr),* $(,)?) => {
        $crate::i18n::Args::new(
            vec![$($name), *],
            vec![$(($value).to_string()), *],
        )
    };
}

/// Como [`t`], mas com o idioma explícito. É o que os testes usam.
pub fn render(msg: Msg, locale: Locale, args: &[(&str, &str)]) -> String {
    let template = msg.template(locale);
    let missing = missing_arguments(template, args);
    if !missing.is_empty() {
        let report = format!(
            "Mensagem {:?} ({}) sem o(s) argumento(s) {:?} [idioma {}]",
            msg,
            msg.key(),
            missing,
            locale
        );
        if cfg!(test) || cfg!(debug_assertions) {
            panic!("GameSync/i18n: {report}");
        }
        log::error!("{report}");
    }
    interpolate(template, args)
}

/// [`t`] para o caso de um argumento `error` só — o formato de quem está dentro
/// de `map_err` e só tem o erro para repassar.
pub fn t_error(msg: Msg, error: &dyn std::fmt::Display) -> String {
    t(msg, &[("error", &error.to_string())])
}

/// Substitui `{nome}` pelos valores de `args`. Os valores **não** são
/// re-escaneados, então um caminho com `{...}` não quebra a mensagem.
pub fn interpolate(template: &str, args: &[(&str, &str)]) -> String {
    let mut output = String::with_capacity(template.len() + 32);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        output.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            // Chave sem fechamento: mantém como está.
            output.push_str(&rest[open..]);
            return output;
        };
        let name = &after[..close];
        match lookup(args, name) {
            Some(value) => output.push_str(value),
            None => {
                let _ = write!(output, "{{{name}}}");
            }
        }
        rest = &after[close + 1..];
    }
    output.push_str(rest);
    output
}

fn lookup<'a>(args: &'a [(&str, &str)], name: &str) -> Option<&'a str> {
    args.iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| *value)
}

/// Nomes de `{placeholder}` usados no texto, na ordem em que aparecem.
pub fn placeholders(template: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            break;
        };
        let name = &after[..close];
        if !name.is_empty() {
            names.push(name);
        }
        rest = &after[close + 1..];
    }
    names
}

fn missing_arguments(template: &str, args: &[(&str, &str)]) -> Vec<String> {
    let mut missing: Vec<String> = Vec::new();
    for name in placeholders(template) {
        if lookup(args, name).is_none() && !missing.iter().any(|known| known == name) {
            missing.push(name.to_string());
        }
    }
    missing
}

// ---- Idioma em uso ---------------------------------------------------------

static CURRENT_LOCALE: OnceLock<RwLock<Option<Locale>>> = OnceLock::new();

fn stored() -> &'static RwLock<Option<Locale>> {
    CURRENT_LOCALE.get_or_init(|| RwLock::new(None))
}

/// Idioma das mensagens do backend: o que foi definido com [`set_locale`] ou,
/// se ninguém definiu nada, o do sistema (via [`crate::system_locale`]).
pub fn current() -> Locale {
    if let Ok(guard) = stored().read() {
        if let Some(locale) = *guard {
            return locale;
        }
    }
    Locale::from_code(crate::system_locale::system_language())
}

/// Define o idioma das mensagens do backend. `None` volta a seguir o sistema.
///
/// O `lib.rs` chama isto no início com o idioma salvo na configuração e de novo
/// sempre que a interface muda o idioma em Configurações.
pub fn set_locale(locale: Option<Locale>) {
    if let Ok(mut guard) = stored().write() {
        *guard = locale;
    }
}

/// Código (`"pt-BR"`, `"en"` ou `"es"`) do idioma que vai ser usado com o
/// idioma pedido — útil para logar a troca sem dependê-lo de novo.
pub fn resolved_code(locale: Option<Locale>) -> &'static str {
    locale
        .unwrap_or_else(|| Locale::from_code(crate::system_locale::system_language()))
        .code()
}

// ---- Catálogo --------------------------------------------------------------

/// Textos de cada mensagem nos três idiomas, indexados pela posição da variante
/// em [`Msg`] (a ordem é verificada pelos testes).
mod tables;

use tables::{ALL_MESSAGES, EN, ES, PT_BR};

#[cfg(test)]
mod tests;
