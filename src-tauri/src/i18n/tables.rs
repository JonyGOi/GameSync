//! Textos de cada mensagem de [`crate::i18n::Msg`] nos tres idiomas.
//!
//! Uma linha por mensagem, na MESMA ordem das variantes de `Msg` (a tabela e
//! indexada por `Msg as usize`; o teste `tables_follow_the_enum_order` falha se
//! alguem reordenar). A chave no fim do comentario e a mesma de `Msg::key`.
//!
//! Os textos em pt-BR sao os que o app sempre mostrou: nao mude sem motivo.
//!
//! Regras dos textos:
//! - `{nome}` e substituido por `i18n::t`; os nomes precisam ser os mesmos nos
//!   tres idiomas (o teste `every_locale_uses_the_same_placeholders` garante).
//! - Sem barra invertida, sem aspas escapadas e sem o sinal de porcentagem: a
//!   tabela usa literais crus onde precisa de aspas.
//!
//! Este arquivo e gerado a partir de um roteiro (ver README da i18n no
//! comentario de `i18n.rs`); editar a mao e permitido, mas mantenha as tres
//! colunas na mesma ordem e a linha no mesmo indice.

use super::Msg;

/// Todas as mensagens, na ordem de `Msg`.
pub(super) const ALL_MESSAGES: [Msg; 298] = [
    Msg::GameInvalid,
    Msg::ScanInterrupted,
    Msg::FoldersNoneSelected,
    Msg::FoldersUnreadable,
    Msg::ArtworkNoCover,
    Msg::GamesNoneSelected,
    Msg::GamesNotFound,
    Msg::SteamPathMissing,
    Msg::SteamProtonToolInvalid,
    Msg::GameNotFound,
    Msg::CloudProviderInvalid,
    Msg::CloudRemoteTraversal,
    Msg::DriveConnectInterrupted,
    Msg::DriveConnectRequiredPush,
    Msg::ConfigPushInterrupted,
    Msg::DriveConnectRequiredPull,
    Msg::ConfigPullInterrupted,
    Msg::BackupInterrupted,
    Msg::RcloneConfigTooLarge,
    Msg::RcloneConfigInvalid,
    Msg::BackupPasswordTooShort,
    Msg::BackupDestinationMissing,
    Msg::BackupLocationMissing,
    Msg::BackupGameNotInstalled,
    Msg::BackupSafetyBackupFailed,
    Msg::BackupImported,
    Msg::ConfigReadFailed,
    Msg::ConfigInvalid,
    Msg::ConfigDirCreateFailed,
    Msg::ConfigSerializeFailed,
    Msg::ConfigWriteFailed,
    Msg::ConfigFinishWriteFailed,
    Msg::PathsCreateDirFailed,
    Msg::PathsConfigDirFailed,
    Msg::PathsDataDirFailed,
    Msg::PathsCacheUnavailable,
    Msg::IoReadFailed,
    Msg::IoOpenFailed,
    Msg::IoWriteFailed,
    Msg::IoReadError,
    Msg::ManifestWriteFailed,
    Msg::ManifestReadFailed,
    Msg::SaveFileUnnamed,
    Msg::ArchivePathEmpty,
    Msg::ArchivePathAbsolute,
    Msg::ArchivePathTraversal,
    Msg::ArchiveSaveOutsideFolder,
    Msg::ArchiveFileReadFailed,
    Msg::ArchiveFileLimit,
    Msg::ArchiveWriteFailed,
    Msg::ArchiveExportNoGames,
    Msg::ArchiveZipFinishFailed,
    Msg::ArchiveZipCreateFailed,
    Msg::ArchiveFilesLimit,
    Msg::ArchiveFileTooBig,
    Msg::ArchiveZipAddFailed,
    Msg::ArchiveTotalLimit,
    Msg::ArchiveExportNoFiles,
    Msg::ArchiveManifestCreateFailed,
    Msg::ArchivePasswordIncorrect,
    Msg::ArchivePasswordRequired,
    Msg::ArchiveZipUnsupported,
    Msg::ArchiveManifestMissing,
    Msg::ArchiveZipCorrupted,
    Msg::ArchiveManifestTooLarge,
    Msg::ArchiveImportManifestInvalid,
    Msg::ArchiveFormatUnknown,
    Msg::ArchiveVersionTooNew,
    Msg::ArchiveSelectNone,
    Msg::ArchiveTotalSafetyLimit,
    Msg::ArchiveRestorePrepareFailed,
    Msg::ArchiveRestoreGameMissing,
    Msg::ArchiveStagingPrepareFailed,
    Msg::ArchiveEntryLimit,
    Msg::ArchiveEntryCorrupted,
    Msg::ArchiveEntrySizeMismatch,
    Msg::ArchiveExtractFailed,
    Msg::ArchiveEntryTooBig,
    Msg::ArchiveEntryTruncated,
    Msg::ArchiveIntegrityFailed,
    Msg::ArchiveLocationEmpty,
    Msg::ArchiveExtractPathInvalid,
    Msg::ArchiveRestoreFailed,
    Msg::FolderScanFolderUnavailable,
    Msg::ScannerJsonInvalid,
    Msg::ScannerEpicManifestInvalid,
    Msg::ScannerLegendaryListInvalid,
    Msg::ScannerManualFolderNotFound,
    Msg::VdfTrailingContent,
    Msg::VdfTrailingBackslash,
    Msg::VdfUnexpectedEnd,
    Msg::VdfUnterminatedString,
    Msg::ArtworkConnectionPrepareFailed,
    Msg::ArtworkSgdbAccessFailed,
    Msg::ArtworkSgdbInvalidResponse,
    Msg::ArtworkSgdbKeyRejected,
    Msg::ArtworkSgdbGameNotFound,
    Msg::ArtworkSgdbRateLimited,
    Msg::ArtworkSgdbHttpError,
    Msg::ArtworkSgdbInvalidJson,
    Msg::ArtworkUnknownError,
    Msg::ArtworkCacheCreateFailed,
    Msg::ArtworkSgdbKeyMissing,
    Msg::ArtworkSgdbKeyInvalid,
    Msg::ArtworkKindInvalid,
    Msg::ArtworkSteamStorePrepareFailed,
    Msg::ArtworkSteamStoreSearchFailed,
    Msg::ArtworkSteamStoreHttpError,
    Msg::ArtworkSteamStoreInvalidResponse,
    Msg::ArtworkSteamStoreInvalidJson,
    Msg::ArtworkRemotePrepareFailed,
    Msg::ArtworkRemoteRequestFailed,
    Msg::ArtworkRemoteHttpError,
    Msg::ArtworkRemoteInvalidResponse,
    Msg::ArtworkGogProductUnavailable,
    Msg::ArtworkWikipediaPageNotFound,
    Msg::ArtworkGameTitle,
    Msg::ArtworkWikipediaNoCover,
    Msg::ArtworkSearchQueryTooShort,
    Msg::ArtworkSteamSubtitle,
    Msg::ArtworkImagesPrepareFailed,
    Msg::ArtworkImagesSearchFailed,
    Msg::ArtworkImagesHttpError,
    Msg::ArtworkImagesReadFailed,
    Msg::ArtworkSteamNoPublicArt,
    Msg::ArtworkSgdbIdInvalid,
    Msg::ArtworkSteamAppIdInvalid,
    Msg::ArtworkSteamGalleryTitle,
    Msg::ArtworkSteamNoPublicArtApp,
    Msg::ArtworkGogIdInvalid,
    Msg::ArtworkWikipediaPageInvalid,
    Msg::ArtworkYoutubeVideoInvalid,
    Msg::ArtworkCacheOpenFailed,
    Msg::ArtworkImagesNoSuitable,
    Msg::ArtworkImagesWrongSize,
    Msg::ArtworkYoutubeMissingKinds,
    Msg::ArtworkSourceNoArt,
    Msg::ArtworkSgdbNoArt,
    Msg::ArtworkAutoNoArtFor,
    Msg::ArtworkAutoApplied,
    Msg::ArtworkAutoNoMatch,
    Msg::ArtworkAutoNotFound,
    Msg::ArtworkGameIdInvalid,
    Msg::ArtworkDirCreateFailed,
    Msg::ArtworkImageFormatUnsupported,
    Msg::ArtworkUrlInvalid,
    Msg::ArtworkUrlUntrusted,
    Msg::ArtworkImageReadFailed,
    Msg::ArtworkDownloadPrepareFailed,
    Msg::ArtworkDownloadFailed,
    Msg::ArtworkImageHttpError,
    Msg::ArtworkImageTooLarge,
    Msg::ArtworkImageInvalidDownload,
    Msg::ArtworkImageSaveFailed,
    Msg::ArtworkImageFinishFailed,
    Msg::ArtworkSelectNone,
    Msg::ArtworkSourceInvalid,
    Msg::ArtworkSgdbNoArtApply,
    Msg::ArtworkCacheClearFailed,
    Msg::LauncherSerializeFailed,
    Msg::LauncherWriteFailed,
    Msg::LauncherSteamAppIdChange,
    Msg::LudusaviManifestInvalid,
    Msg::LudusaviManifestNoGames,
    Msg::LudusaviManifestReadFailed,
    Msg::LudusaviPathNotWindowsAbsolute,
    Msg::SavesIndexReadFailed,
    Msg::SavesIndexInvalid,
    Msg::SavesIndexSerializeFailed,
    Msg::SavesIndexWriteFailed,
    Msg::SavesIndexSaveFailed,
    Msg::SavesManifestStatusGameCount,
    Msg::SavesManifestStatusGameNotFound,
    Msg::SavesManifestStatusAddFolderHint,
    Msg::SavesManifestStatusUpdateHint,
    Msg::SavesManifestStatusNotDownloaded,
    Msg::SavesManifestStatusDownloadHint,
    Msg::SavesPathOutsideRoot,
    Msg::SavesPathInvalid,
    Msg::SavesPathEmpty,
    Msg::SavesVersionIdInvalid,
    Msg::SavesLocationNoneSelected,
    Msg::SavesLocationsGone,
    Msg::SavesSnapshotCreateFailed,
    Msg::SavesSnapshotCopyFailed,
    Msg::SavesSnapshotNoFiles,
    Msg::SavesSnapshotSerializeFailed,
    Msg::SavesSnapshotWriteFailed,
    Msg::SavesSnapshotCreated,
    Msg::SavesLauncherFixUnchanged,
    Msg::SavesLauncherFixRecreated,
    Msg::SavesLauncherFixFailed,
    Msg::SavesLauncherFixNoExecutable,
    Msg::SavesVersionReadFailed,
    Msg::SavesSnapshotInvalid,
    Msg::SavesVersionOtherGame,
    Msg::SavesVersionNoFiles,
    Msg::SavesLocationMissing,
    Msg::SavesSnapshotUnsafePath,
    Msg::SavesSnapshotEscape,
    Msg::SavesSnapshotFileMissing,
    Msg::SavesSnapshotHashInvalid,
    Msg::SavesRestoreFailed,
    Msg::SavesVersionRestored,
    Msg::SavesVersionNotFound,
    Msg::SavesVersionDeleteFailed,
    Msg::SavesManifestUpdateFailed,
    Msg::SavesManifestDownloadFailed,
    Msg::SavesManifestReadError,
    Msg::SavesManifestIncomplete,
    Msg::SavesManifestNotUtf8,
    Msg::SavesLocationMissingPath,
    Msg::SavesLocationAlreadyAdded,
    Msg::CloudTokenMissing,
    Msg::CloudTokenIncomplete,
    Msg::CloudDriveTokenParseFailed,
    Msg::CloudGoogleNoToken,
    Msg::CloudRcloneCustomConfig,
    Msg::CloudRcloneNotFoundPortable,
    Msg::CloudDriveStartFailed,
    Msg::CloudRcloneReadAuth,
    Msg::CloudRcloneFollowAuth,
    Msg::CloudDriveExpired,
    Msg::CloudGoogleFollowAuthFailed,
    Msg::CloudGoogleFinishAuthFailed,
    Msg::CloudDriveNotAuthorized,
    Msg::CloudRcloneNotFoundSettings,
    Msg::CloudRcloneTempConfigFailed,
    Msg::CloudRcloneRunFailed,
    Msg::CloudRcloneNotFoundRestart,
    Msg::CloudStatusReady,
    Msg::CloudStatusRcloneAvailable,
    Msg::CloudDisabled,
    Msg::CloudConflictNewer,
    Msg::CloudVersionLocalMissing,
    Msg::CloudVersionRemoteInvalid,
    Msg::CloudVersionAlreadyLocal,
    Msg::CloudVersionOtherGame,
    Msg::CloudCredentialsHint,
    Msg::CloudConfigLocalMissing,
    Msg::CloudConfigPushed,
    Msg::CloudConfigNotOnDrive,
    Msg::CloudConfigReadDownloadedFailed,
    Msg::CloudConfigDriveInvalid,
    Msg::CloudConfigLocalNewest,
    Msg::CloudConfigApplied,
    Msg::CloudBackupAllConfigError,
    Msg::SecurityVaultAccessFailed,
    Msg::SecurityVaultStoreFailed,
    Msg::SecurityVaultReadFailed,
    Msg::SecurityVaultDeleteFailed,
    Msg::SecuritySgdbKeyInvalid,
    Msg::SteamBinUnterminatedString,
    Msg::SteamBinNotUtf8,
    Msg::SteamBinTruncatedInt,
    Msg::SteamBinNestedTooDeep,
    Msg::SteamBinUnknownType,
    Msg::SteamBinNoEndMarker,
    Msg::SteamBinNullByte,
    Msg::SteamCompatToolMissing,
    Msg::SteamCompatToolInvalid,
    Msg::SteamDirCreateFailed,
    Msg::SteamShortcutsWriteFailed,
    Msg::SteamShortcutsFinishFailed,
    Msg::SteamConfigMissing,
    Msg::SteamConfigReadFailed,
    Msg::SteamShortcutMissing,
    Msg::SteamInstallNotFound,
    Msg::SteamProfileNotFound,
    Msg::SteamShortcutsReadFailed,
    Msg::SteamShortcutsInvalid,
    Msg::SteamCloseRequestFailedExitMenu,
    Msg::SteamCloseRequestFailed,
    Msg::SteamExeNotFoundAt,
    Msg::SteamOpenFailed,
    Msg::SteamInstallNotFoundShort,
    Msg::SteamCloseTimeout,
    Msg::SteamExeMissing,
    Msg::SteamShortcutRecreated,
    Msg::SteamGamesNoneSelected,
    Msg::SteamExeMissingForGame,
    Msg::SteamShortcutsUpdated,
    Msg::SteamShortcutsNoneOwned,
    Msg::SteamShortcutsNoneAtAll,
    Msg::CloudBackupGameFailed,
    Msg::CloudBackupGameFailedDrive,
    Msg::CloudRcloneFailed,
    Msg::CloudRemoteMissing,
    Msg::CloudRemoteInvalid,
    Msg::CloudPortBusy,
    Msg::CloudRateLimited,
    Msg::CloudCredentialsMissing,
    Msg::UnexpectedVdfClose,
    Msg::VdfKeyWithoutName,
    Msg::VdfUnclosedBlock,
    Msg::ScannerEpicManifestSkipped,
    Msg::ScannerLegendarySkipped,
    Msg::ScannerHeroicSkipped,
];

/// Português do Brasil (padrão do app).
pub(super) const PT_BR: [&str; 298] = [
    "Jogo inválido.", // GameInvalid
    "A varredura foi interrompida: {error}", // ScanInterrupted
    "Nenhuma pasta foi selecionada.", // FoldersNoneSelected
    "Estas pastas não existem ou não podem ser acessadas: {list}", // FoldersUnreadable
    "{game}: {source} não forneceu uma capa ({applied}).", // ArtworkNoCover
    "Selecione pelo menos um jogo.", // GamesNoneSelected
    "Os jogos selecionados não foram encontrados na última varredura.", // GamesNotFound
    "O caminho informado para a Steam não existe.", // SteamPathMissing
    "O nome da ferramenta Proton é inválido.", // SteamProtonToolInvalid
    "Jogo não encontrado. Atualize a biblioteca.", // GameNotFound
    "Provedor de nuvem inválido.", // CloudProviderInvalid
    "A pasta remota não pode conter ..", // CloudRemoteTraversal
    "A conexão com o Google Drive foi interrompida: {error}", // DriveConnectInterrupted
    "Conecte o Google Drive antes de enviar a configuração.", // DriveConnectRequiredPush
    "O envio da configuração foi interrompido: {error}", // ConfigPushInterrupted
    "Conecte o Google Drive antes de buscar a configuração.", // DriveConnectRequiredPull
    "A busca da configuração foi interrompida: {error}", // ConfigPullInterrupted
    "O backup foi interrompido: {error}", // BackupInterrupted
    "O arquivo de configuração do rclone é grande demais.", // RcloneConfigTooLarge
    "O conteúdo não parece um rclone.conf válido.", // RcloneConfigInvalid
    "Use uma senha com pelo menos 4 caracteres.", // BackupPasswordTooShort
    "Escolha onde salvar o backup.", // BackupDestinationMissing
    "O local {location} de {game} não foi encontrado neste computador.", // BackupLocationMissing
    "Alguns locais do backup não puderam ser restaurados porque o jogo não está instalado.", // BackupGameNotInstalled
    "A restauração foi cancelada porque o backup de segurança de {game} falhou: {error}", // BackupSafetyBackupFailed
    "Backup importado com sucesso: {games} jogos, {locations} locais, {files} arquivos", // BackupImported
    "Não foi possível ler {path}: {error}", // ConfigReadFailed
    "O arquivo de configuração está inválido: {error}", // ConfigInvalid
    "Não foi possível criar a pasta de configuração: {error}", // ConfigDirCreateFailed
    "Não foi possível serializar a configuração: {error}", // ConfigSerializeFailed
    "Não foi possível gravar a configuração: {error}", // ConfigWriteFailed
    "Não foi possível concluir a gravação da configuração: {error}", // ConfigFinishWriteFailed
    "Não foi possível criar {path}: {error}", // PathsCreateDirFailed
    "Não foi possível localizar a pasta de configuração: {error}", // PathsConfigDirFailed
    "Não foi possível localizar a pasta de dados: {error}", // PathsDataDirFailed
    "Cache indisponível: {error}", // PathsCacheUnavailable
    "Não foi possível ler {path}: {error}", // IoReadFailed
    "Não foi possível abrir {path}: {error}", // IoOpenFailed
    "Não foi possível gravar {path}: {error}", // IoWriteFailed
    "Falha ao ler {path}: {error}", // IoReadError
    "Não foi possível gravar o manifesto: {error}", // ManifestWriteFailed
    "Não foi possível ler o manifesto: {error}", // ManifestReadFailed
    "Arquivo de save sem nome.", // SaveFileUnnamed
    "O backup contém um caminho vazio.", // ArchivePathEmpty
    "O backup contém um caminho absoluto inseguro.", // ArchivePathAbsolute
    "O backup contém um caminho com travessia (..).", // ArchivePathTraversal
    "O arquivo de save está fora da pasta esperada.", // ArchiveSaveOutsideFolder
    "Falha ao ler o arquivo: {error}", // ArchiveFileReadFailed
    "O arquivo excede o limite de segurança de 4 GB.", // ArchiveFileLimit
    "Falha ao gravar o backup: {error}", // ArchiveWriteFailed
    "Nenhum jogo com saves para exportar.", // ArchiveExportNoGames
    "Não foi possível finalizar o ZIP: {error}", // ArchiveZipFinishFailed
    "Não foi possível criar o ZIP: {error}", // ArchiveZipCreateFailed
    "O backup excede o limite de 100.000 arquivos.", // ArchiveFilesLimit
    "O arquivo {path} excede o limite de 4 GB.", // ArchiveFileTooBig
    "Não foi possível adicionar {entry}: {error}", // ArchiveZipAddFailed
    "O backup excede o limite de 16 GB.", // ArchiveTotalLimit
    "Nenhum arquivo de save foi encontrado nos jogos selecionados.", // ArchiveExportNoFiles
    "Não foi possível gerar o manifesto: {error}", // ArchiveManifestCreateFailed
    "Senha incorreta ou ausente para este backup.", // ArchivePasswordIncorrect
    "Este backup está protegido por senha.", // ArchivePasswordRequired
    "Formato de ZIP não suportado: {message}", // ArchiveZipUnsupported
    "O backup não contém um manifest.json válido.", // ArchiveManifestMissing
    "Backup inválido ou corrompido: {error}", // ArchiveZipCorrupted
    "O manifest.json do backup é grande demais.", // ArchiveManifestTooLarge
    "Manifesto do backup inválido: {error}", // ArchiveImportManifestInvalid
    "Este arquivo não é um backup do GameSync.", // ArchiveFormatUnknown
    "Este backup foi criado por uma versão mais nova do GameSync.", // ArchiveVersionTooNew
    "Selecione pelo menos um local para restaurar.", // ArchiveSelectNone
    "O backup excede o limite de segurança de 16 GB.", // ArchiveTotalSafetyLimit
    "Não foi possível preparar a restauração: {error}", // ArchiveRestorePrepareFailed
    "O jogo {game} não está instalado ou o local não foi encontrado.", // ArchiveRestoreGameMissing
    "Não foi possível preparar {path}: {error}", // ArchiveStagingPrepareFailed
    "Um arquivo do backup excede o limite de 4 GB.", // ArchiveEntryLimit
    "Arquivo {path} ausente ou corrompido: {error}", // ArchiveEntryCorrupted
    "Tamanho inesperado em {path}.", // ArchiveEntrySizeMismatch
    "Falha ao extrair {path}: {error}", // ArchiveExtractFailed
    "Arquivo {path} maior que o declarado.", // ArchiveEntryTooBig
    "Arquivo {path} truncado no backup.", // ArchiveEntryTruncated
    "Falha de integridade (SHA-256) em {path}.", // ArchiveIntegrityFailed
    "Local de arquivo sem conteúdo.", // ArchiveLocationEmpty
    "Caminho de extração inválido.", // ArchiveExtractPathInvalid
    "Não foi possível restaurar {path}: {error}", // ArchiveRestoreFailed
    "A pasta não existe ou não pode ser acessada: {path}", // FolderScanFolderUnavailable
    "JSON inválido: {error}", // ScannerJsonInvalid
    "manifesto Epic não é um objeto", // ScannerEpicManifestInvalid
    "lista do Legendary não é um objeto", // ScannerLegendaryListInvalid
    "Pasta manual não encontrada: {folder}", // ScannerManualFolderNotFound
    "conteúdo inesperado depois do fim do arquivo VDF", // VdfTrailingContent
    "barra invertida no fim do arquivo VDF", // VdfTrailingBackslash
    "fim inesperado do arquivo VDF", // VdfUnexpectedEnd
    "string sem aspas de fechamento no arquivo VDF", // VdfUnterminatedString
    "Não foi possível preparar a conexão: {error}", // ArtworkConnectionPrepareFailed
    "Não foi possível acessar a SteamGridDB: {error}", // ArtworkSgdbAccessFailed
    "Resposta inválida da SteamGridDB: {error}", // ArtworkSgdbInvalidResponse
    "A chave da SteamGridDB foi recusada. Confira a chave nas configurações.", // ArtworkSgdbKeyRejected
    "A SteamGridDB não encontrou esse jogo.", // ArtworkSgdbGameNotFound
    "Limite de consultas da SteamGridDB atingido. Aguarde um pouco.", // ArtworkSgdbRateLimited
    "SteamGridDB respondiu com HTTP {status}.", // ArtworkSgdbHttpError
    "A resposta da SteamGridDB não é um JSON válido: {error}", // ArtworkSgdbInvalidJson
    "erro desconhecido", // ArtworkUnknownError
    "Não foi possível criar o cache: {error}", // ArtworkCacheCreateFailed
    "Configure sua chave da SteamGridDB nas configurações para buscar capas.", // ArtworkSgdbKeyMissing
    "Essa chave não parece uma chave válida da SteamGridDB.", // ArtworkSgdbKeyInvalid
    "Tipo de arte inválido.", // ArtworkKindInvalid
    "Não foi possível preparar a busca na Steam: {error}", // ArtworkSteamStorePrepareFailed
    "Falha ao buscar na loja da Steam: {error}", // ArtworkSteamStoreSearchFailed
    "A loja da Steam respondeu com HTTP {status}.", // ArtworkSteamStoreHttpError
    "Resposta inválida da loja da Steam: {error}", // ArtworkSteamStoreInvalidResponse
    "A loja da Steam não retornou JSON válido: {error}", // ArtworkSteamStoreInvalidJson
    "Não foi possível preparar a conexão com {context}: {error}", // ArtworkRemotePrepareFailed
    "Falha ao consultar {context}: {error}", // ArtworkRemoteRequestFailed
    "{context} respondeu com HTTP {status}.", // ArtworkRemoteHttpError
    "Resposta inválida de {context}: {error}", // ArtworkRemoteInvalidResponse
    "O produto não está mais disponível na GOG.", // ArtworkGogProductUnavailable
    "A página da Wikipedia não foi encontrada.", // ArtworkWikipediaPageNotFound
    "Jogo", // ArtworkGameTitle
    "A Wikipedia não tem uma capa para este jogo.", // ArtworkWikipediaNoCover
    "Digite pelo menos dois caracteres para buscar.", // ArtworkSearchQueryTooShort
    "Steam · App {app_id}", // ArtworkSteamSubtitle
    "Não foi possível preparar a busca de imagens: {error}", // ArtworkImagesPrepareFailed
    "Falha na busca de imagens: {error}", // ArtworkImagesSearchFailed
    "A busca de imagens respondeu com HTTP {status}.", // ArtworkImagesHttpError
    "Não foi possível ler a busca de imagens: {error}", // ArtworkImagesReadFailed
    "A Steam não tinha artes públicas para este jogo.", // ArtworkSteamNoPublicArt
    "Identificador da SteamGridDB inválido.", // ArtworkSgdbIdInvalid
    "App ID da Steam inválido.", // ArtworkSteamAppIdInvalid
    "Steam {app_id}", // ArtworkSteamGalleryTitle
    "A Steam não tem artes públicas para este app.", // ArtworkSteamNoPublicArtApp
    "Identificador da GOG inválido.", // ArtworkGogIdInvalid
    "Página da Wikipedia inválida.", // ArtworkWikipediaPageInvalid
    "Vídeo do YouTube inválido.", // ArtworkYoutubeVideoInvalid
    "Não foi possível abrir o cache: {error}", // ArtworkCacheOpenFailed
    "Nenhuma imagem adequada foi encontrada.", // ArtworkImagesNoSuitable
    "As imagens encontradas não têm o tamanho adequado.", // ArtworkImagesWrongSize
    "O vídeo não tem artes para os tipos que faltam.", // ArtworkYoutubeMissingKinds
    "{source} não tinha artes para este jogo.", // ArtworkSourceNoArt
    "A SteamGridDB não tinha artes para este jogo.", // ArtworkSgdbNoArt
    "{game}: nenhuma arte disponível", // ArtworkAutoNoArtFor
    "Artes automáticas de {source} aplicadas a {game} ({kinds} tipos)", // ArtworkAutoApplied
    "nenhum jogo correspondente foi encontrado", // ArtworkAutoNoMatch
    "Não encontrei artes automáticas para “{game}”. {detail} Tente ajustar o nome ou usar a galeria manual.", // ArtworkAutoNotFound
    "Identificador de jogo inválido.", // ArtworkGameIdInvalid
    "Não foi possível criar a pasta de artes: {error}", // ArtworkDirCreateFailed
    "Formato de imagem não suportado.", // ArtworkImageFormatUnsupported
    "URL de imagem inválida.", // ArtworkUrlInvalid
    "A fonte retornou uma URL de imagem não confiável.", // ArtworkUrlUntrusted
    "Não foi possível ler a imagem: {error}", // ArtworkImageReadFailed
    "Não foi possível preparar o download: {error}", // ArtworkDownloadPrepareFailed
    "Falha ao baixar a imagem: {error}", // ArtworkDownloadFailed
    "A imagem respondeu com HTTP {status}.", // ArtworkImageHttpError
    "A imagem é maior que o limite de 25 MB.", // ArtworkImageTooLarge
    "O arquivo baixado não é uma imagem PNG, JPEG ou WebP válida.", // ArtworkImageInvalidDownload
    "Não foi possível guardar a imagem: {error}", // ArtworkImageSaveFailed
    "Não foi possível concluir a gravação da imagem: {error}", // ArtworkImageFinishFailed
    "Escolha pelo menos uma arte para aplicar.", // ArtworkSelectNone
    "Fonte de artes inválida.", // ArtworkSourceInvalid
    "A SteamGridDB não tem artes para este jogo.", // ArtworkSgdbNoArtApply
    "Não foi possível limpar o cache: {error}", // ArtworkCacheClearFailed
    "Não foi possível serializar os dados do launcher: {error}", // LauncherSerializeFailed
    "Não foi possível gravar os dados do launcher: {error}", // LauncherWriteFailed
    "AppID da Steam: {from} -> {to}", // LauncherSteamAppIdChange
    "O manifesto Ludusavi está inválido: {error}", // LudusaviManifestInvalid
    "O manifesto Ludusavi não contém jogos.", // LudusaviManifestNoGames
    "Não foi possível ler o manifesto em {path}: {error}", // LudusaviManifestReadFailed
    "O caminho não é absoluto do Windows.", // LudusaviPathNotWindowsAbsolute
    "Não foi possível ler o índice de saves: {error}", // SavesIndexReadFailed
    "Índice de saves inválido: {error}", // SavesIndexInvalid
    "Não foi possível serializar o índice: {error}", // SavesIndexSerializeFailed
    "Não foi possível escrever {path}: {error}", // SavesIndexWriteFailed
    "Não foi possível salvar o índice em {path}: {error}", // SavesIndexSaveFailed
    "Manifesto Ludusavi: {count} jogos", // SavesManifestStatusGameCount
    "Jogo não encontrado no manifesto Ludusavi", // SavesManifestStatusGameNotFound
    "Você pode adicionar uma pasta de saves manualmente nas configurações do jogo.", // SavesManifestStatusAddFolderHint
    "Atualize o manifesto nas configurações de saves.", // SavesManifestStatusUpdateHint
    "Manifesto Ludusavi ainda não baixado", // SavesManifestStatusNotDownloaded
    "Abrir as configurações de saves baixa o manifesto automaticamente.", // SavesManifestStatusDownloadHint
    "Arquivo fora da pasta de saves: {path}", // SavesPathOutsideRoot
    "O save contém um caminho inválido.", // SavesPathInvalid
    "Caminho de save vazio.", // SavesPathEmpty
    "Identificador de versão inválido.", // SavesVersionIdInvalid
    "Selecione pelo menos um local de save.", // SavesLocationNoneSelected
    "Os locais selecionados não existem mais.", // SavesLocationsGone
    "Não foi possível criar a versão: {error}", // SavesSnapshotCreateFailed
    "Não foi possível copiar {path} para a versão: {error}", // SavesSnapshotCopyFailed
    "Nenhum arquivo de save foi encontrado nos locais selecionados.", // SavesSnapshotNoFiles
    "Não foi possível serializar o snapshot: {error}", // SavesSnapshotSerializeFailed
    "Não foi possível gravar o snapshot: {error}", // SavesSnapshotWriteFailed
    "Snapshot {version} criado para {game} ({files} arquivos, {bytes} bytes)", // SavesSnapshotCreated
    "atalho da Steam já estava igual", // SavesLauncherFixUnchanged
    "atalho da Steam recriado ({game})", // SavesLauncherFixRecreated
    "não foi possível recriar o atalho: {error}", // SavesLauncherFixFailed
    "executável do jogo não encontrado para recriar o atalho", // SavesLauncherFixNoExecutable
    "Versão não encontrada: {error}", // SavesVersionReadFailed
    "Snapshot inválido: {error}", // SavesSnapshotInvalid
    "Esta versão pertence a outro jogo.", // SavesVersionOtherGame
    "A versão não contém arquivos para os locais escolhidos.", // SavesVersionNoFiles
    "O local {location} não existe mais neste computador.", // SavesLocationMissing
    "O snapshot contém um caminho inseguro.", // SavesSnapshotUnsafePath
    "O snapshot tentou escrever fora da pasta de saves.", // SavesSnapshotEscape
    "Arquivo ausente no snapshot: {path}", // SavesSnapshotFileMissing
    "Hash inválido no snapshot: {path}", // SavesSnapshotHashInvalid
    "Falha ao restaurar {path}: {error}", // SavesRestoreFailed
    "Versão {version} restaurada para {path} ({files} arquivos)", // SavesVersionRestored
    "Versão não encontrada.", // SavesVersionNotFound
    "Não foi possível apagar a versão: {error}", // SavesVersionDeleteFailed
    "Não foi possível atualizar o manifesto: {error}", // SavesManifestUpdateFailed
    "Não foi possível baixar o manifesto: {error}", // SavesManifestDownloadFailed
    "Falha ao ler o manifesto: {error}", // SavesManifestReadError
    "O manifesto baixado parece incompleto.", // SavesManifestIncomplete
    "O manifesto não está em UTF-8: {error}", // SavesManifestNotUtf8
    "Esta pasta ou arquivo de save não existe.", // SavesLocationMissingPath
    "Este local já está cadastrado.", // SavesLocationAlreadyAdded
    "O rclone não retornou o token de autorização.", // CloudTokenMissing
    "Token de autorização incompleto.", // CloudTokenIncomplete
    "Não foi possível interpretar o token do Google Drive: {error}", // CloudDriveTokenParseFailed
    "O Google não devolveu um token válido.", // CloudGoogleNoToken
    "Remova o caminho de configuração personalizada do rclone para usar a conexão automática.", // CloudRcloneCustomConfig
    "O rclone não foi encontrado. Instale o rclone ou use a versão portátil do GameSync.", // CloudRcloneNotFoundPortable
    "Não foi possível iniciar a conexão com o Google Drive: {error}", // CloudDriveStartFailed
    "Não foi possível ler a autorização do rclone.", // CloudRcloneReadAuth
    "Não foi possível acompanhar a autorização do rclone.", // CloudRcloneFollowAuth
    "A autorização do Google Drive expirou. Tente conectar novamente.", // CloudDriveExpired
    "Falha ao acompanhar a autorização do Google: {error}", // CloudGoogleFollowAuthFailed
    "Falha ao concluir a autorização do Google: {error}", // CloudGoogleFinishAuthFailed
    "O Google Drive não autorizou a conexão. {detail}", // CloudDriveNotAuthorized
    "O rclone não foi encontrado. Instale o rclone ou informe o caminho nas configurações.", // CloudRcloneNotFoundSettings
    "Não foi possível preparar a configuração temporária do rclone: {error}", // CloudRcloneTempConfigFailed
    "Não foi possível executar o rclone: {error}", // CloudRcloneRunFailed
    "rclone não encontrado. Instale o rclone e reinicie o GameSync.", // CloudRcloneNotFoundRestart
    "Pronto para sincronizar.", // CloudStatusReady
    "rclone disponível.", // CloudStatusRcloneAvailable
    "Ative a sincronização na nuvem nas configurações.", // CloudDisabled
    "Conflito: existe uma versão mais recente na nuvem. Baixe ou force o envio.", // CloudConflictNewer
    "A versão local não foi encontrada.", // CloudVersionLocalMissing
    "Versão remota inválida.", // CloudVersionRemoteInvalid
    "Esta versão já existe localmente.", // CloudVersionAlreadyLocal
    "A versão baixada pertence a outro jogo.", // CloudVersionOtherGame
    "Cole o conteúdo do rclone.conf; ele fica no cofre do sistema e nunca é gravado no config.json.", // CloudCredentialsHint
    "A configuração local ainda não existe.", // CloudConfigLocalMissing
    "Configuração enviada para o Drive.", // CloudConfigPushed
    "Ainda não há configuração no Drive.", // CloudConfigNotOnDrive
    "Não foi possível ler a configuração baixada: {error}", // CloudConfigReadDownloadedFailed
    "A configuração no Drive está inválida: {error}", // CloudConfigDriveInvalid
    "A configuração local já é a mais nova.", // CloudConfigLocalNewest
    "Configuração do Drive aplicada neste computador.", // CloudConfigApplied
    "configuração (Drive): {error}", // CloudBackupAllConfigError
    "Não foi possível acessar o cofre do sistema: {error}", // SecurityVaultAccessFailed
    "Não foi possível guardar a credencial no cofre: {error}", // SecurityVaultStoreFailed
    "Não foi possível ler a credencial do cofre: {error}", // SecurityVaultReadFailed
    "Não foi possível remover a credencial do cofre: {error}", // SecurityVaultDeleteFailed
    "A chave da SteamGridDB parece inválida.", // SecuritySgdbKeyInvalid
    "String binária sem terminador.", // SteamBinUnterminatedString
    "String binária não é UTF-8 válida.", // SteamBinNotUtf8
    "Inteiro truncado no arquivo binário.", // SteamBinTruncatedInt
    "Bloco binário aninhado demais.", // SteamBinNestedTooDeep
    "Tipo binário desconhecido 0x{byte}.", // SteamBinUnknownType
    "Arquivo binário sem marcador de fim.", // SteamBinNoEndMarker
    "Texto contém byte nulo.", // SteamBinNullByte
    "CompatToolMapping não existe no config.vdf.", // SteamCompatToolMissing
    "CompatToolMapping inválido.", // SteamCompatToolInvalid
    "Não foi possível criar a pasta da Steam: {error}", // SteamDirCreateFailed
    "Não foi possível gravar o shortcuts.vdf: {error}", // SteamShortcutsWriteFailed
    "Não foi possível concluir o shortcuts.vdf: {error}", // SteamShortcutsFinishFailed
    "config.vdf da Steam não foi encontrado.", // SteamConfigMissing
    "Não foi possível ler o config.vdf: {error}", // SteamConfigReadFailed
    "Esse jogo ainda não tem atalho na Steam.", // SteamShortcutMissing
    "A instalação da Steam não foi encontrada. Informe o caminho nas configurações.", // SteamInstallNotFound
    "Nenhum perfil da Steam foi encontrado.", // SteamProfileNotFound
    "Não foi possível ler o shortcuts.vdf: {error}", // SteamShortcutsReadFailed
    "shortcuts.vdf inválido: {error}", // SteamShortcutsInvalid
    "Não foi possível pedir para a Steam fechar: {error}. Feche pelo menu Steam → Sair.", // SteamCloseRequestFailedExitMenu
    "Não foi possível pedir para a Steam fechar: {error}", // SteamCloseRequestFailed
    "Não encontrei a Steam em {path}.", // SteamExeNotFoundAt
    "Não foi possível abrir a Steam: {error}", // SteamOpenFailed
    "Não encontrei a instalação da Steam.", // SteamInstallNotFoundShort
    "A Steam não fechou em 30 segundos. Feche pelo menu Steam → Sair e abra de novo.", // SteamCloseTimeout
    "O executável {path} não existe neste computador.", // SteamExeMissing
    "Atalho da Steam de {game} recriado a partir dos dados do launcher.", // SteamShortcutRecreated
    "Nenhum jogo foi selecionado.", // SteamGamesNoneSelected
    "Executável não encontrado para {game}; atalho ignorado.", // SteamExeMissingForGame
    "Atalhos Steam atualizados: {added} adicionados, {updated} atualizados, {skipped} ignorados.", // SteamShortcutsUpdated
    "Nenhum atalho pertencente ao GameSync foi encontrado para os jogos selecionados.", // SteamShortcutsNoneOwned
    "A Steam não tem atalhos criados pelo GameSync.", // SteamShortcutsNoneAtAll
    "Falha no jogo {game}: {error}", // CloudBackupGameFailed
    "Falha no envio de {game} (Drive): {error}", // CloudBackupGameFailedDrive
    "O rclone falhou: {detail}", // CloudRcloneFailed
    "Configure o remote do rclone, por exemplo gdrive:.", // CloudRemoteMissing
    "O remote precisa incluir o nome configurado no rclone (ex.: gdrive:).", // CloudRemoteInvalid
    "Outro programa está usando a porta {port}, que o Google exige para o login. Feche esse programa (ou reinicie o computador) e tente de novo.", // CloudPortBusy
    "O Google bloqueou temporariamente o login automático (erro 403: rate_limit_exceeded). Esse limite é do aplicativo público usado pelo rclone, não da sua conta. Aguarde algumas horas e tente de novo. Em Avançado, você também pode usar uma configuração própria do rclone se já tiver uma.", // CloudRateLimited
    "Nenhuma credencial da nuvem está guardada. Conecte o Google Drive ou importe uma configuração do rclone.", // CloudCredentialsMissing
    "fechamento VDF inesperado", // UnexpectedVdfClose
    "chave VDF sem nome", // VdfKeyWithoutName
    "bloco VDF sem fechamento", // VdfUnclosedBlock
    "Manifesto Epic ignorado ({path}): {error}", // ScannerEpicManifestSkipped
    "Lista do Legendary ignorada ({path}): {error}", // ScannerLegendarySkipped
    "Cache do Heroic ignorado ({path}): {error}", // ScannerHeroicSkipped
];

/// Inglês.
pub(super) const EN: [&str; 298] = [
    "Invalid game.", // GameInvalid
    "The scan was interrupted: {error}", // ScanInterrupted
    "No folder was selected.", // FoldersNoneSelected
    "These folders do not exist or cannot be accessed: {list}", // FoldersUnreadable
    "{game}: {source} did not provide a cover ({applied}).", // ArtworkNoCover
    "Select at least one game.", // GamesNoneSelected
    "The selected games were not found in the last scan.", // GamesNotFound
    "The Steam path you entered does not exist.", // SteamPathMissing
    "The Proton tool name is invalid.", // SteamProtonToolInvalid
    "Game not found. Refresh your library.", // GameNotFound
    "Invalid cloud provider.", // CloudProviderInvalid
    "The remote folder cannot contain ..", // CloudRemoteTraversal
    "The Google Drive connection was interrupted: {error}", // DriveConnectInterrupted
    "Connect Google Drive before uploading the configuration.", // DriveConnectRequiredPush
    "The upload of the configuration was interrupted: {error}", // ConfigPushInterrupted
    "Connect Google Drive before fetching the configuration.", // DriveConnectRequiredPull
    "Fetching the configuration was interrupted: {error}", // ConfigPullInterrupted
    "The backup was interrupted: {error}", // BackupInterrupted
    "The rclone configuration file is too large.", // RcloneConfigTooLarge
    "This content does not look like a valid rclone.conf.", // RcloneConfigInvalid
    "Use a password with at least 4 characters.", // BackupPasswordTooShort
    "Choose where to save the backup.", // BackupDestinationMissing
    "The {location} location of {game} was not found on this computer.", // BackupLocationMissing
    "Some backup locations could not be restored because the game is not installed.", // BackupGameNotInstalled
    "The restore was canceled because the safety backup of {game} failed: {error}", // BackupSafetyBackupFailed
    "Backup imported successfully: {games} games, {locations} locations, {files} files", // BackupImported
    "Could not read {path}: {error}", // ConfigReadFailed
    "The configuration file is invalid: {error}", // ConfigInvalid
    "Could not create the configuration folder: {error}", // ConfigDirCreateFailed
    "Could not serialize the configuration: {error}", // ConfigSerializeFailed
    "Could not write the configuration: {error}", // ConfigWriteFailed
    "Could not finish writing the configuration: {error}", // ConfigFinishWriteFailed
    "Could not create {path}: {error}", // PathsCreateDirFailed
    "Could not locate the configuration folder: {error}", // PathsConfigDirFailed
    "Could not locate the data folder: {error}", // PathsDataDirFailed
    "Cache unavailable: {error}", // PathsCacheUnavailable
    "Could not read {path}: {error}", // IoReadFailed
    "Could not open {path}: {error}", // IoOpenFailed
    "Could not write {path}: {error}", // IoWriteFailed
    "Failed to read {path}: {error}", // IoReadError
    "Could not write the manifest: {error}", // ManifestWriteFailed
    "Could not read the manifest: {error}", // ManifestReadFailed
    "Save file without a name.", // SaveFileUnnamed
    "The backup contains an empty path.", // ArchivePathEmpty
    "The backup contains an unsafe absolute path.", // ArchivePathAbsolute
    "The backup contains a path with traversal (..).", // ArchivePathTraversal
    "The save file is outside the expected folder.", // ArchiveSaveOutsideFolder
    "Failed to read the file: {error}", // ArchiveFileReadFailed
    "The file exceeds the 4 GB safety limit.", // ArchiveFileLimit
    "Failed to write the backup: {error}", // ArchiveWriteFailed
    "No games with saves to export.", // ArchiveExportNoGames
    "Could not finalize the ZIP: {error}", // ArchiveZipFinishFailed
    "Could not create the ZIP: {error}", // ArchiveZipCreateFailed
    "The backup exceeds the limit of 100,000 files.", // ArchiveFilesLimit
    "The file {path} exceeds the 4 GB limit.", // ArchiveFileTooBig
    "Could not add {entry}: {error}", // ArchiveZipAddFailed
    "The backup exceeds the 16 GB limit.", // ArchiveTotalLimit
    "No save files were found in the selected games.", // ArchiveExportNoFiles
    "Could not generate the manifest: {error}", // ArchiveManifestCreateFailed
    "Wrong or missing password for this backup.", // ArchivePasswordIncorrect
    "This backup is password-protected.", // ArchivePasswordRequired
    "Unsupported ZIP format: {message}", // ArchiveZipUnsupported
    "The backup does not contain a valid manifest.json.", // ArchiveManifestMissing
    "Invalid or corrupted backup: {error}", // ArchiveZipCorrupted
    "The backup manifest.json is too large.", // ArchiveManifestTooLarge
    "Invalid backup manifest: {error}", // ArchiveImportManifestInvalid
    "This file is not a GameSync backup.", // ArchiveFormatUnknown
    "This backup was created by a newer GameSync version.", // ArchiveVersionTooNew
    "Select at least one location to restore.", // ArchiveSelectNone
    "The backup exceeds the 16 GB safety limit.", // ArchiveTotalSafetyLimit
    "Could not prepare the restore: {error}", // ArchiveRestorePrepareFailed
    "The game {game} is not installed or the location was not found.", // ArchiveRestoreGameMissing
    "Could not prepare {path}: {error}", // ArchiveStagingPrepareFailed
    "A file in the backup exceeds the 4 GB limit.", // ArchiveEntryLimit
    "File {path} missing or corrupted: {error}", // ArchiveEntryCorrupted
    "Unexpected size in {path}.", // ArchiveEntrySizeMismatch
    "Failed to extract {path}: {error}", // ArchiveExtractFailed
    "File {path} is larger than declared.", // ArchiveEntryTooBig
    "File {path} is truncated in the backup.", // ArchiveEntryTruncated
    "Integrity check (SHA-256) failed in {path}.", // ArchiveIntegrityFailed
    "File location without content.", // ArchiveLocationEmpty
    "Invalid extraction path.", // ArchiveExtractPathInvalid
    "Could not restore {path}: {error}", // ArchiveRestoreFailed
    "The folder does not exist or cannot be accessed: {path}", // FolderScanFolderUnavailable
    "Invalid JSON: {error}", // ScannerJsonInvalid
    "Epic manifest is not an object", // ScannerEpicManifestInvalid
    "Legendary list is not an object", // ScannerLegendaryListInvalid
    "Manual folder not found: {folder}", // ScannerManualFolderNotFound
    "unexpected content after the end of the VDF file", // VdfTrailingContent
    "trailing backslash at the end of the VDF file", // VdfTrailingBackslash
    "unexpected end of the VDF file", // VdfUnexpectedEnd
    "unterminated string in the VDF file", // VdfUnterminatedString
    "Could not prepare the connection: {error}", // ArtworkConnectionPrepareFailed
    "Could not reach SteamGridDB: {error}", // ArtworkSgdbAccessFailed
    "Invalid response from SteamGridDB: {error}", // ArtworkSgdbInvalidResponse
    "The SteamGridDB key was rejected. Check the key in the settings.", // ArtworkSgdbKeyRejected
    "SteamGridDB did not find that game.", // ArtworkSgdbGameNotFound
    "SteamGridDB rate limit reached. Please wait a bit.", // ArtworkSgdbRateLimited
    "SteamGridDB responded with HTTP {status}.", // ArtworkSgdbHttpError
    "The SteamGridDB response is not valid JSON: {error}", // ArtworkSgdbInvalidJson
    "unknown error", // ArtworkUnknownError
    "Could not create the cache: {error}", // ArtworkCacheCreateFailed
    "Set your SteamGridDB key in the settings to search for artwork.", // ArtworkSgdbKeyMissing
    "That key does not look like a valid SteamGridDB key.", // ArtworkSgdbKeyInvalid
    "Invalid artwork type.", // ArtworkKindInvalid
    "Could not prepare the Steam search: {error}", // ArtworkSteamStorePrepareFailed
    "Failed to search the Steam store: {error}", // ArtworkSteamStoreSearchFailed
    "The Steam store responded with HTTP {status}.", // ArtworkSteamStoreHttpError
    "Invalid response from the Steam store: {error}", // ArtworkSteamStoreInvalidResponse
    "The Steam store did not return valid JSON: {error}", // ArtworkSteamStoreInvalidJson
    "Could not prepare the connection with {context}: {error}", // ArtworkRemotePrepareFailed
    "Failed to query {context}: {error}", // ArtworkRemoteRequestFailed
    "{context} responded with HTTP {status}.", // ArtworkRemoteHttpError
    "Invalid response from {context}: {error}", // ArtworkRemoteInvalidResponse
    "The product is no longer available on GOG.", // ArtworkGogProductUnavailable
    "The Wikipedia page was not found.", // ArtworkWikipediaPageNotFound
    "Game", // ArtworkGameTitle
    "Wikipedia has no cover for this game.", // ArtworkWikipediaNoCover
    "Type at least two characters to search.", // ArtworkSearchQueryTooShort
    "Steam · App {app_id}", // ArtworkSteamSubtitle
    "Could not prepare the image search: {error}", // ArtworkImagesPrepareFailed
    "Image search failed: {error}", // ArtworkImagesSearchFailed
    "The image search responded with HTTP {status}.", // ArtworkImagesHttpError
    "Could not read the image search: {error}", // ArtworkImagesReadFailed
    "Steam had no public artwork for this game.", // ArtworkSteamNoPublicArt
    "Invalid SteamGridDB identifier.", // ArtworkSgdbIdInvalid
    "Invalid Steam App ID.", // ArtworkSteamAppIdInvalid
    "Steam {app_id}", // ArtworkSteamGalleryTitle
    "Steam has no public artwork for this app.", // ArtworkSteamNoPublicArtApp
    "Invalid GOG identifier.", // ArtworkGogIdInvalid
    "Invalid Wikipedia page.", // ArtworkWikipediaPageInvalid
    "Invalid YouTube video.", // ArtworkYoutubeVideoInvalid
    "Could not open the cache: {error}", // ArtworkCacheOpenFailed
    "No suitable image was found.", // ArtworkImagesNoSuitable
    "The images found are not the right size.", // ArtworkImagesWrongSize
    "The video has no artwork for the missing types.", // ArtworkYoutubeMissingKinds
    "{source} had no artwork for this game.", // ArtworkSourceNoArt
    "SteamGridDB had no artwork for this game.", // ArtworkSgdbNoArt
    "{game}: no artwork available", // ArtworkAutoNoArtFor
    "Automatic artwork from {source} applied to {game} ({kinds} types)", // ArtworkAutoApplied
    "no matching game was found", // ArtworkAutoNoMatch
    "I couldn't find automatic artwork for “{game}”. {detail} Try adjusting the name or using the manual gallery.", // ArtworkAutoNotFound
    "Invalid game identifier.", // ArtworkGameIdInvalid
    "Could not create the artwork folder: {error}", // ArtworkDirCreateFailed
    "Unsupported image format.", // ArtworkImageFormatUnsupported
    "Invalid image URL.", // ArtworkUrlInvalid
    "The source returned an untrusted image URL.", // ArtworkUrlUntrusted
    "Could not read the image: {error}", // ArtworkImageReadFailed
    "Could not prepare the download: {error}", // ArtworkDownloadPrepareFailed
    "Failed to download the image: {error}", // ArtworkDownloadFailed
    "The image responded with HTTP {status}.", // ArtworkImageHttpError
    "The image is larger than the 25 MB limit.", // ArtworkImageTooLarge
    "The downloaded file is not a valid PNG, JPEG or WebP image.", // ArtworkImageInvalidDownload
    "Could not save the image: {error}", // ArtworkImageSaveFailed
    "Could not finish writing the image: {error}", // ArtworkImageFinishFailed
    "Choose at least one artwork to apply.", // ArtworkSelectNone
    "Invalid artwork source.", // ArtworkSourceInvalid
    "SteamGridDB has no artwork for this game.", // ArtworkSgdbNoArtApply
    "Could not clear the cache: {error}", // ArtworkCacheClearFailed
    "Could not serialize the launcher data: {error}", // LauncherSerializeFailed
    "Could not write the launcher data: {error}", // LauncherWriteFailed
    "Steam AppID: {from} -> {to}", // LauncherSteamAppIdChange
    "The Ludusavi manifest is invalid: {error}", // LudusaviManifestInvalid
    "The Ludusavi manifest contains no games.", // LudusaviManifestNoGames
    "Could not read the manifest at {path}: {error}", // LudusaviManifestReadFailed
    "The path is not an absolute Windows path.", // LudusaviPathNotWindowsAbsolute
    "Could not read the saves index: {error}", // SavesIndexReadFailed
    "Invalid saves index: {error}", // SavesIndexInvalid
    "Could not serialize the index: {error}", // SavesIndexSerializeFailed
    "Could not write {path}: {error}", // SavesIndexWriteFailed
    "Could not save the index at {path}: {error}", // SavesIndexSaveFailed
    "Ludusavi manifest: {count} games", // SavesManifestStatusGameCount
    "Game not found in the Ludusavi manifest", // SavesManifestStatusGameNotFound
    "You can add a saves folder manually in the game settings.", // SavesManifestStatusAddFolderHint
    "Update the manifest in the saves settings.", // SavesManifestStatusUpdateHint
    "Ludusavi manifest not downloaded yet", // SavesManifestStatusNotDownloaded
    "Opening the saves settings downloads the manifest automatically.", // SavesManifestStatusDownloadHint
    "File outside the saves folder: {path}", // SavesPathOutsideRoot
    "The save contains an invalid path.", // SavesPathInvalid
    "Empty save path.", // SavesPathEmpty
    "Invalid version identifier.", // SavesVersionIdInvalid
    "Select at least one save location.", // SavesLocationNoneSelected
    "The selected locations no longer exist.", // SavesLocationsGone
    "Could not create the version: {error}", // SavesSnapshotCreateFailed
    "Could not copy {path} into the version: {error}", // SavesSnapshotCopyFailed
    "No save files were found in the selected locations.", // SavesSnapshotNoFiles
    "Could not serialize the snapshot: {error}", // SavesSnapshotSerializeFailed
    "Could not write the snapshot: {error}", // SavesSnapshotWriteFailed
    "Snapshot {version} created for {game} ({files} files, {bytes} bytes)", // SavesSnapshotCreated
    "Steam shortcut was already up to date", // SavesLauncherFixUnchanged
    "Steam shortcut recreated ({game})", // SavesLauncherFixRecreated
    "could not recreate the shortcut: {error}", // SavesLauncherFixFailed
    "game executable not found to recreate the shortcut", // SavesLauncherFixNoExecutable
    "Version not found: {error}", // SavesVersionReadFailed
    "Invalid snapshot: {error}", // SavesSnapshotInvalid
    "This version belongs to another game.", // SavesVersionOtherGame
    "The version has no files for the chosen locations.", // SavesVersionNoFiles
    "The {location} location no longer exists on this computer.", // SavesLocationMissing
    "The snapshot contains an unsafe path.", // SavesSnapshotUnsafePath
    "The snapshot tried to write outside the saves folder.", // SavesSnapshotEscape
    "File missing from the snapshot: {path}", // SavesSnapshotFileMissing
    "Invalid hash in the snapshot: {path}", // SavesSnapshotHashInvalid
    "Failed to restore {path}: {error}", // SavesRestoreFailed
    "Version {version} restored to {path} ({files} files)", // SavesVersionRestored
    "Version not found.", // SavesVersionNotFound
    "Could not delete the version: {error}", // SavesVersionDeleteFailed
    "Could not update the manifest: {error}", // SavesManifestUpdateFailed
    "Could not download the manifest: {error}", // SavesManifestDownloadFailed
    "Failed to read the manifest: {error}", // SavesManifestReadError
    "The downloaded manifest looks incomplete.", // SavesManifestIncomplete
    "The manifest is not UTF-8: {error}", // SavesManifestNotUtf8
    "This save folder or file does not exist.", // SavesLocationMissingPath
    "This location is already added.", // SavesLocationAlreadyAdded
    "rclone did not return the authorization token.", // CloudTokenMissing
    "Incomplete authorization token.", // CloudTokenIncomplete
    "Could not parse the Google Drive token: {error}", // CloudDriveTokenParseFailed
    "Google did not return a valid token.", // CloudGoogleNoToken
    "Remove the custom rclone configuration path to use the automatic connection.", // CloudRcloneCustomConfig
    "rclone was not found. Install rclone or use the portable GameSync build.", // CloudRcloneNotFoundPortable
    "Could not start the Google Drive connection: {error}", // CloudDriveStartFailed
    "Could not read the rclone authorization.", // CloudRcloneReadAuth
    "Could not follow the rclone authorization.", // CloudRcloneFollowAuth
    "The Google Drive authorization expired. Try connecting again.", // CloudDriveExpired
    "Failed to follow the Google authorization: {error}", // CloudGoogleFollowAuthFailed
    "Failed to finish the Google authorization: {error}", // CloudGoogleFinishAuthFailed
    "Google Drive did not authorize the connection. {detail}", // CloudDriveNotAuthorized
    "rclone was not found. Install rclone or set its path in the settings.", // CloudRcloneNotFoundSettings
    "Could not prepare the temporary rclone configuration: {error}", // CloudRcloneTempConfigFailed
    "Could not run rclone: {error}", // CloudRcloneRunFailed
    "rclone not found. Install rclone and restart GameSync.", // CloudRcloneNotFoundRestart
    "Ready to sync.", // CloudStatusReady
    "rclone available.", // CloudStatusRcloneAvailable
    "Turn on cloud sync in the settings.", // CloudDisabled
    "Conflict: a newer version exists in the cloud. Download it or force the upload.", // CloudConflictNewer
    "The local version was not found.", // CloudVersionLocalMissing
    "Invalid remote version.", // CloudVersionRemoteInvalid
    "This version already exists locally.", // CloudVersionAlreadyLocal
    "The downloaded version belongs to another game.", // CloudVersionOtherGame
    "Paste the contents of rclone.conf; it is kept in the system vault and never written to config.json.", // CloudCredentialsHint
    "The local configuration does not exist yet.", // CloudConfigLocalMissing
    "Configuration uploaded to Drive.", // CloudConfigPushed
    "There is no configuration on Drive yet.", // CloudConfigNotOnDrive
    "Could not read the downloaded configuration: {error}", // CloudConfigReadDownloadedFailed
    "The configuration on Drive is invalid: {error}", // CloudConfigDriveInvalid
    "The local configuration is already the newest.", // CloudConfigLocalNewest
    "Drive configuration applied on this computer.", // CloudConfigApplied
    "configuration (Drive): {error}", // CloudBackupAllConfigError
    "Could not access the system vault: {error}", // SecurityVaultAccessFailed
    "Could not store the credential in the vault: {error}", // SecurityVaultStoreFailed
    "Could not read the credential from the vault: {error}", // SecurityVaultReadFailed
    "Could not remove the credential from the vault: {error}", // SecurityVaultDeleteFailed
    "The SteamGridDB key looks invalid.", // SecuritySgdbKeyInvalid
    "Binary string without a terminator.", // SteamBinUnterminatedString
    "Binary string is not valid UTF-8.", // SteamBinNotUtf8
    "Truncated integer in the binary file.", // SteamBinTruncatedInt
    "Binary block nested too deeply.", // SteamBinNestedTooDeep
    "Unknown binary type 0x{byte}.", // SteamBinUnknownType
    "Binary file without an end marker.", // SteamBinNoEndMarker
    "Text contains a null byte.", // SteamBinNullByte
    "CompatToolMapping does not exist in config.vdf.", // SteamCompatToolMissing
    "Invalid CompatToolMapping.", // SteamCompatToolInvalid
    "Could not create the Steam folder: {error}", // SteamDirCreateFailed
    "Could not write shortcuts.vdf: {error}", // SteamShortcutsWriteFailed
    "Could not finish shortcuts.vdf: {error}", // SteamShortcutsFinishFailed
    "The Steam config.vdf was not found.", // SteamConfigMissing
    "Could not read config.vdf: {error}", // SteamConfigReadFailed
    "This game has no Steam shortcut yet.", // SteamShortcutMissing
    "The Steam installation was not found. Set the path in the settings.", // SteamInstallNotFound
    "No Steam profile was found.", // SteamProfileNotFound
    "Could not read shortcuts.vdf: {error}", // SteamShortcutsReadFailed
    "Invalid shortcuts.vdf: {error}", // SteamShortcutsInvalid
    "Could not ask Steam to close: {error}. Close it from the Steam → Exit menu.", // SteamCloseRequestFailedExitMenu
    "Could not ask Steam to close: {error}", // SteamCloseRequestFailed
    "I couldn't find Steam at {path}.", // SteamExeNotFoundAt
    "Could not open Steam: {error}", // SteamOpenFailed
    "I couldn't find the Steam installation.", // SteamInstallNotFoundShort
    "Steam did not close within 30 seconds. Close it from the Steam → Exit menu and open it again.", // SteamCloseTimeout
    "The executable {path} does not exist on this computer.", // SteamExeMissing
    "Steam shortcut for {game} recreated from the launcher data.", // SteamShortcutRecreated
    "No game was selected.", // SteamGamesNoneSelected
    "Executable not found for {game}; shortcut skipped.", // SteamExeMissingForGame
    "Steam shortcuts updated: {added} added, {updated} updated, {skipped} skipped.", // SteamShortcutsUpdated
    "No GameSync-owned shortcut was found for the selected games.", // SteamShortcutsNoneOwned
    "Steam has no shortcuts created by GameSync.", // SteamShortcutsNoneAtAll
    "Game {game} failed: {error}", // CloudBackupGameFailed
    "Upload of {game} (Drive) failed: {error}", // CloudBackupGameFailedDrive
    "rclone failed: {detail}", // CloudRcloneFailed
    "Configure the rclone remote, for example gdrive:.", // CloudRemoteMissing
    "The remote must include the name configured in rclone (e.g. gdrive:).", // CloudRemoteInvalid
    "Another program is using port {port}, which Google requires for the login. Close that program (or restart the computer) and try again.", // CloudPortBusy
    "Google temporarily blocked the automatic login (error 403: rate_limit_exceeded). This limit belongs to the public app used by rclone, not to your account. Wait a few hours and try again. Under Advanced you can also use your own rclone configuration if you already have one.", // CloudRateLimited
    "No cloud credential is stored. Connect Google Drive or import an rclone configuration.", // CloudCredentialsMissing
    "unexpected VDF close", // UnexpectedVdfClose
    "VDF key without a name", // VdfKeyWithoutName
    "unclosed VDF block", // VdfUnclosedBlock
    "Epic manifest skipped ({path}): {error}", // ScannerEpicManifestSkipped
    "Legendary list skipped ({path}): {error}", // ScannerLegendarySkipped
    "Heroic cache skipped ({path}): {error}", // ScannerHeroicSkipped
];

/// Espanhol.
pub(super) const ES: [&str; 298] = [
    "Juego no válido.", // GameInvalid
    "La búsqueda se interrumpió: {error}", // ScanInterrupted
    "No se seleccionó ninguna carpeta.", // FoldersNoneSelected
    "Estas carpetas no existen o no se puede acceder a ellas: {list}", // FoldersUnreadable
    "{game}: {source} no proporcionó una portada ({applied}).", // ArtworkNoCover
    "Selecciona al menos un juego.", // GamesNoneSelected
    "Los juegos seleccionados no se encontraron en la última búsqueda.", // GamesNotFound
    "La ruta de Steam indicada no existe.", // SteamPathMissing
    "El nombre de la herramienta Proton no es válido.", // SteamProtonToolInvalid
    "Juego no encontrado. Actualiza la biblioteca.", // GameNotFound
    "Proveedor de nube no válido.", // CloudProviderInvalid
    "La carpeta remota no puede contener ..", // CloudRemoteTraversal
    "La conexión con Google Drive se interrumpió: {error}", // DriveConnectInterrupted
    "Conecta Google Drive antes de subir la configuración.", // DriveConnectRequiredPush
    "La subida de la configuración se interrumpió: {error}", // ConfigPushInterrupted
    "Conecta Google Drive antes de buscar la configuración.", // DriveConnectRequiredPull
    "La búsqueda de la configuración se interrumpió: {error}", // ConfigPullInterrupted
    "La copia de seguridad se interrumpió: {error}", // BackupInterrupted
    "El archivo de configuración de rclone es demasiado grande.", // RcloneConfigTooLarge
    "El contenido no parece un rclone.conf válido.", // RcloneConfigInvalid
    "Usa una contraseña de al menos 4 caracteres.", // BackupPasswordTooShort
    "Elige dónde guardar la copia de seguridad.", // BackupDestinationMissing
    "La ubicación {location} de {game} no se encontró en este equipo.", // BackupLocationMissing
    "Algunas ubicaciones de la copia no se pudieron restaurar porque el juego no está instalado.", // BackupGameNotInstalled
    "La restauración se canceló porque falló la copia de seguridad de {game}: {error}", // BackupSafetyBackupFailed
    "Copia importada correctamente: {games} juegos, {locations} ubicaciones, {files} archivos", // BackupImported
    "No se pudo leer {path}: {error}", // ConfigReadFailed
    "El archivo de configuración no es válido: {error}", // ConfigInvalid
    "No se pudo crear la carpeta de configuración: {error}", // ConfigDirCreateFailed
    "No se pudo serializar la configuración: {error}", // ConfigSerializeFailed
    "No se pudo guardar la configuración: {error}", // ConfigWriteFailed
    "No se pudo terminar de guardar la configuración: {error}", // ConfigFinishWriteFailed
    "No se pudo crear {path}: {error}", // PathsCreateDirFailed
    "No se pudo localizar la carpeta de configuración: {error}", // PathsConfigDirFailed
    "No se pudo localizar la carpeta de datos: {error}", // PathsDataDirFailed
    "Caché no disponible: {error}", // PathsCacheUnavailable
    "No se pudo leer {path}: {error}", // IoReadFailed
    "No se pudo abrir {path}: {error}", // IoOpenFailed
    "No se pudo guardar {path}: {error}", // IoWriteFailed
    "Error al leer {path}: {error}", // IoReadError
    "No se pudo guardar el manifiesto: {error}", // ManifestWriteFailed
    "No se pudo leer el manifiesto: {error}", // ManifestReadFailed
    "Archivo de partida sin nombre.", // SaveFileUnnamed
    "La copia contiene una ruta vacía.", // ArchivePathEmpty
    "La copia contiene una ruta absoluta no segura.", // ArchivePathAbsolute
    "La copia contiene una ruta con salto de directorio (..).", // ArchivePathTraversal
    "El archivo de partida está fuera de la carpeta esperada.", // ArchiveSaveOutsideFolder
    "Error al leer el archivo: {error}", // ArchiveFileReadFailed
    "El archivo supera el límite de seguridad de 4 GB.", // ArchiveFileLimit
    "Error al guardar la copia: {error}", // ArchiveWriteFailed
    "Ningún juego con partidas para exportar.", // ArchiveExportNoGames
    "No se pudo finalizar el ZIP: {error}", // ArchiveZipFinishFailed
    "No se pudo crear el ZIP: {error}", // ArchiveZipCreateFailed
    "La copia supera el límite de 100.000 archivos.", // ArchiveFilesLimit
    "El archivo {path} supera el límite de 4 GB.", // ArchiveFileTooBig
    "No se pudo agregar {entry}: {error}", // ArchiveZipAddFailed
    "La copia supera el límite de 16 GB.", // ArchiveTotalLimit
    "No se encontró ningún archivo de partida en los juegos seleccionados.", // ArchiveExportNoFiles
    "No se pudo generar el manifiesto: {error}", // ArchiveManifestCreateFailed
    "Contraseña incorrecta o ausente para esta copia.", // ArchivePasswordIncorrect
    "Esta copia está protegida con contraseña.", // ArchivePasswordRequired
    "Formato de ZIP no compatible: {message}", // ArchiveZipUnsupported
    "La copia no contiene un manifest.json válido.", // ArchiveManifestMissing
    "Copia no válida o dañada: {error}", // ArchiveZipCorrupted
    "El manifest.json de la copia es demasiado grande.", // ArchiveManifestTooLarge
    "Manifiesto de la copia no válido: {error}", // ArchiveImportManifestInvalid
    "Este archivo no es una copia de GameSync.", // ArchiveFormatUnknown
    "Esta copia se creó con una versión más nueva de GameSync.", // ArchiveVersionTooNew
    "Selecciona al menos una ubicación para restaurar.", // ArchiveSelectNone
    "La copia supera el límite de seguridad de 16 GB.", // ArchiveTotalSafetyLimit
    "No se pudo preparar la restauración: {error}", // ArchiveRestorePrepareFailed
    "El juego {game} no está instalado o no se encontró la ubicación.", // ArchiveRestoreGameMissing
    "No se pudo preparar {path}: {error}", // ArchiveStagingPrepareFailed
    "Un archivo de la copia supera el límite de 4 GB.", // ArchiveEntryLimit
    "Archivo {path} ausente o dañado: {error}", // ArchiveEntryCorrupted
    "Tamaño inesperado en {path}.", // ArchiveEntrySizeMismatch
    "Error al extraer {path}: {error}", // ArchiveExtractFailed
    "El archivo {path} es mayor que lo declarado.", // ArchiveEntryTooBig
    "El archivo {path} está truncado en la copia.", // ArchiveEntryTruncated
    "Error de integridad (SHA-256) en {path}.", // ArchiveIntegrityFailed
    "Ubicación de archivo sin contenido.", // ArchiveLocationEmpty
    "Ruta de extracción no válida.", // ArchiveExtractPathInvalid
    "No se pudo restaurar {path}: {error}", // ArchiveRestoreFailed
    "La carpeta no existe o no se puede acceder a ella: {path}", // FolderScanFolderUnavailable
    "JSON no válido: {error}", // ScannerJsonInvalid
    "el manifiesto de Epic no es un objeto", // ScannerEpicManifestInvalid
    "la lista de Legendary no es un objeto", // ScannerLegendaryListInvalid
    "Carpeta manual no encontrada: {folder}", // ScannerManualFolderNotFound
    "contenido inesperado después del final del archivo VDF", // VdfTrailingContent
    "barra invertida al final del archivo VDF", // VdfTrailingBackslash
    "final inesperado del archivo VDF", // VdfUnexpectedEnd
    "cadena sin comillas de cierre en el archivo VDF", // VdfUnterminatedString
    "No se pudo preparar la conexión: {error}", // ArtworkConnectionPrepareFailed
    "No se pudo acceder a SteamGridDB: {error}", // ArtworkSgdbAccessFailed
    "Respuesta no válida de SteamGridDB: {error}", // ArtworkSgdbInvalidResponse
    "SteamGridDB rechazó la clave. Revísala en los ajustes.", // ArtworkSgdbKeyRejected
    "SteamGridDB no encontró ese juego.", // ArtworkSgdbGameNotFound
    "Se alcanzó el límite de consultas de SteamGridDB. Espera un poco.", // ArtworkSgdbRateLimited
    "SteamGridDB respondió con HTTP {status}.", // ArtworkSgdbHttpError
    "La respuesta de SteamGridDB no es un JSON válido: {error}", // ArtworkSgdbInvalidJson
    "error desconocido", // ArtworkUnknownError
    "No se pudo crear la caché: {error}", // ArtworkCacheCreateFailed
    "Configura tu clave de SteamGridDB en los ajustes para buscar portadas.", // ArtworkSgdbKeyMissing
    "Esa clave no parece una clave válida de SteamGridDB.", // ArtworkSgdbKeyInvalid
    "Tipo de arte no válido.", // ArtworkKindInvalid
    "No se pudo preparar la búsqueda en Steam: {error}", // ArtworkSteamStorePrepareFailed
    "Error al buscar en la tienda de Steam: {error}", // ArtworkSteamStoreSearchFailed
    "La tienda de Steam respondió con HTTP {status}.", // ArtworkSteamStoreHttpError
    "Respuesta no válida de la tienda de Steam: {error}", // ArtworkSteamStoreInvalidResponse
    "La tienda de Steam no devolvió un JSON válido: {error}", // ArtworkSteamStoreInvalidJson
    "No se pudo preparar la conexión con {context}: {error}", // ArtworkRemotePrepareFailed
    "Error al consultar {context}: {error}", // ArtworkRemoteRequestFailed
    "{context} respondió con HTTP {status}.", // ArtworkRemoteHttpError
    "Respuesta no válida de {context}: {error}", // ArtworkRemoteInvalidResponse
    "El producto ya no está disponible en GOG.", // ArtworkGogProductUnavailable
    "No se encontró la página de Wikipedia.", // ArtworkWikipediaPageNotFound
    "Juego", // ArtworkGameTitle
    "Wikipedia no tiene portada para este juego.", // ArtworkWikipediaNoCover
    "Escribe al menos dos caracteres para buscar.", // ArtworkSearchQueryTooShort
    "Steam · App {app_id}", // ArtworkSteamSubtitle
    "No se pudo preparar la búsqueda de imágenes: {error}", // ArtworkImagesPrepareFailed
    "Error en la búsqueda de imágenes: {error}", // ArtworkImagesSearchFailed
    "La búsqueda de imágenes respondió con HTTP {status}.", // ArtworkImagesHttpError
    "No se pudo leer la búsqueda de imágenes: {error}", // ArtworkImagesReadFailed
    "Steam no tenía ilustraciones públicas para este juego.", // ArtworkSteamNoPublicArt
    "Identificador de SteamGridDB no válido.", // ArtworkSgdbIdInvalid
    "App ID de Steam no válido.", // ArtworkSteamAppIdInvalid
    "Steam {app_id}", // ArtworkSteamGalleryTitle
    "Steam no tiene ilustraciones públicas para esta app.", // ArtworkSteamNoPublicArtApp
    "Identificador de GOG no válido.", // ArtworkGogIdInvalid
    "Página de Wikipedia no válida.", // ArtworkWikipediaPageInvalid
    "Vídeo de YouTube no válido.", // ArtworkYoutubeVideoInvalid
    "No se pudo abrir la caché: {error}", // ArtworkCacheOpenFailed
    "No se encontró ninguna imagen adecuada.", // ArtworkImagesNoSuitable
    "Las imágenes encontradas no tienen el tamaño adecuado.", // ArtworkImagesWrongSize
    "El vídeo no tiene ilustraciones para los tipos que faltan.", // ArtworkYoutubeMissingKinds
    "{source} no tenía ilustraciones para este juego.", // ArtworkSourceNoArt
    "SteamGridDB no tenía ilustraciones para este juego.", // ArtworkSgdbNoArt
    "{game}: ninguna ilustración disponible", // ArtworkAutoNoArtFor
    "Ilustraciones automáticas de {source} aplicadas a {game} ({kinds} tipos)", // ArtworkAutoApplied
    "no se encontró ningún juego correspondiente", // ArtworkAutoNoMatch
    "No encontré ilustraciones automáticas para “{game}”. {detail} Prueba a ajustar el nombre o a usar la galería manual.", // ArtworkAutoNotFound
    "Identificador de juego no válido.", // ArtworkGameIdInvalid
    "No se pudo crear la carpeta de ilustraciones: {error}", // ArtworkDirCreateFailed
    "Formato de imagen no compatible.", // ArtworkImageFormatUnsupported
    "URL de imagen no válida.", // ArtworkUrlInvalid
    "La fuente devolvió una URL de imagen no confiable.", // ArtworkUrlUntrusted
    "No se pudo leer la imagen: {error}", // ArtworkImageReadFailed
    "No se pudo preparar la descarga: {error}", // ArtworkDownloadPrepareFailed
    "Error al descargar la imagen: {error}", // ArtworkDownloadFailed
    "La imagen respondió con HTTP {status}.", // ArtworkImageHttpError
    "La imagen supera el límite de 25 MB.", // ArtworkImageTooLarge
    "El archivo descargado no es una imagen PNG, JPEG o WebP válida.", // ArtworkImageInvalidDownload
    "No se pudo guardar la imagen: {error}", // ArtworkImageSaveFailed
    "No se pudo terminar de guardar la imagen: {error}", // ArtworkImageFinishFailed
    "Elige al menos una ilustración para aplicar.", // ArtworkSelectNone
    "Fuente de ilustraciones no válida.", // ArtworkSourceInvalid
    "SteamGridDB no tiene ilustraciones para este juego.", // ArtworkSgdbNoArtApply
    "No se pudo limpiar la caché: {error}", // ArtworkCacheClearFailed
    "No se pudo serializar los datos del launcher: {error}", // LauncherSerializeFailed
    "No se pudo guardar los datos del launcher: {error}", // LauncherWriteFailed
    "AppID de Steam: {from} -> {to}", // LauncherSteamAppIdChange
    "El manifiesto de Ludusavi no es válido: {error}", // LudusaviManifestInvalid
    "El manifiesto de Ludusavi no contiene juegos.", // LudusaviManifestNoGames
    "No se pudo leer el manifiesto en {path}: {error}", // LudusaviManifestReadFailed
    "La ruta no es absoluta de Windows.", // LudusaviPathNotWindowsAbsolute
    "No se pudo leer el índice de partidas: {error}", // SavesIndexReadFailed
    "Índice de partidas no válido: {error}", // SavesIndexInvalid
    "No se pudo serializar el índice: {error}", // SavesIndexSerializeFailed
    "No se pudo escribir {path}: {error}", // SavesIndexWriteFailed
    "No se pudo guardar el índice en {path}: {error}", // SavesIndexSaveFailed
    "Manifiesto de Ludusavi: {count} juegos", // SavesManifestStatusGameCount
    "Juego no encontrado en el manifiesto de Ludusavi", // SavesManifestStatusGameNotFound
    "Puedes agregar una carpeta de partidas manualmente en los ajustes del juego.", // SavesManifestStatusAddFolderHint
    "Actualiza el manifiesto en los ajustes de partidas.", // SavesManifestStatusUpdateHint
    "Manifiesto de Ludusavi aún no descargado", // SavesManifestStatusNotDownloaded
    "Abrir los ajustes de partidas descarga el manifiesto automáticamente.", // SavesManifestStatusDownloadHint
    "Archivo fuera de la carpeta de partidas: {path}", // SavesPathOutsideRoot
    "La partida contiene una ruta no válida.", // SavesPathInvalid
    "Ruta de partida vacía.", // SavesPathEmpty
    "Identificador de versión no válido.", // SavesVersionIdInvalid
    "Selecciona al menos una ubicación de partida.", // SavesLocationNoneSelected
    "Las ubicaciones seleccionadas ya no existen.", // SavesLocationsGone
    "No se pudo crear la versión: {error}", // SavesSnapshotCreateFailed
    "No se pudo copiar {path} a la versión: {error}", // SavesSnapshotCopyFailed
    "No se encontró ningún archivo de partida en las ubicaciones seleccionadas.", // SavesSnapshotNoFiles
    "No se pudo serializar la instantánea: {error}", // SavesSnapshotSerializeFailed
    "No se pudo guardar la instantánea: {error}", // SavesSnapshotWriteFailed
    "Instantánea {version} creada para {game} ({files} archivos, {bytes} bytes)", // SavesSnapshotCreated
    "el acceso de Steam ya estaba igual", // SavesLauncherFixUnchanged
    "acceso de Steam recreado ({game})", // SavesLauncherFixRecreated
    "no se pudo recrear el acceso: {error}", // SavesLauncherFixFailed
    "no se encontró el ejecutable del juego para recrear el acceso", // SavesLauncherFixNoExecutable
    "Versión no encontrada: {error}", // SavesVersionReadFailed
    "Instantánea no válida: {error}", // SavesSnapshotInvalid
    "Esta versión pertenece a otro juego.", // SavesVersionOtherGame
    "La versión no contiene archivos para las ubicaciones elegidas.", // SavesVersionNoFiles
    "La ubicación {location} ya no existe en este equipo.", // SavesLocationMissing
    "La instantánea contiene una ruta no segura.", // SavesSnapshotUnsafePath
    "La instantánea intentó escribir fuera de la carpeta de partidas.", // SavesSnapshotEscape
    "Archivo ausente en la instantánea: {path}", // SavesSnapshotFileMissing
    "Hash no válido en la instantánea: {path}", // SavesSnapshotHashInvalid
    "Error al restaurar {path}: {error}", // SavesRestoreFailed
    "Versión {version} restaurada en {path} ({files} archivos)", // SavesVersionRestored
    "Versión no encontrada.", // SavesVersionNotFound
    "No se pudo borrar la versión: {error}", // SavesVersionDeleteFailed
    "No se pudo actualizar el manifiesto: {error}", // SavesManifestUpdateFailed
    "No se pudo descargar el manifiesto: {error}", // SavesManifestDownloadFailed
    "Error al leer el manifiesto: {error}", // SavesManifestReadError
    "El manifiesto descargado parece incompleto.", // SavesManifestIncomplete
    "El manifiesto no está en UTF-8: {error}", // SavesManifestNotUtf8
    "Esta carpeta o archivo de partida no existe.", // SavesLocationMissingPath
    "Esta ubicación ya está registrada.", // SavesLocationAlreadyAdded
    "rclone no devolvió el token de autorización.", // CloudTokenMissing
    "Token de autorización incompleto.", // CloudTokenIncomplete
    "No se pudo interpretar el token de Google Drive: {error}", // CloudDriveTokenParseFailed
    "Google no devolvió un token válido.", // CloudGoogleNoToken
    "Quita la ruta de configuración personalizada de rclone para usar la conexión automática.", // CloudRcloneCustomConfig
    "No se encontró rclone. Instala rclone o usa la versión portátil de GameSync.", // CloudRcloneNotFoundPortable
    "No se pudo iniciar la conexión con Google Drive: {error}", // CloudDriveStartFailed
    "No se pudo leer la autorización de rclone.", // CloudRcloneReadAuth
    "No se pudo seguir la autorización de rclone.", // CloudRcloneFollowAuth
    "La autorización de Google Drive expiró. Vuelve a conectar.", // CloudDriveExpired
    "Error al seguir la autorización de Google: {error}", // CloudGoogleFollowAuthFailed
    "Error al completar la autorización de Google: {error}", // CloudGoogleFinishAuthFailed
    "Google Drive no autorizó la conexión. {detail}", // CloudDriveNotAuthorized
    "No se encontró rclone. Instala rclone o indica la ruta en los ajustes.", // CloudRcloneNotFoundSettings
    "No se pudo preparar la configuración temporal de rclone: {error}", // CloudRcloneTempConfigFailed
    "No se pudo ejecutar rclone: {error}", // CloudRcloneRunFailed
    "rclone no encontrado. Instala rclone y reinicia GameSync.", // CloudRcloneNotFoundRestart
    "Listo para sincronizar.", // CloudStatusReady
    "rclone disponible.", // CloudStatusRcloneAvailable
    "Activa la sincronización en la nube en los ajustes.", // CloudDisabled
    "Conflicto: hay una versión más reciente en la nube. Descágala o fuerza la subida.", // CloudConflictNewer
    "No se encontró la versión local.", // CloudVersionLocalMissing
    "Versión remota no válida.", // CloudVersionRemoteInvalid
    "Esta versión ya existe localmente.", // CloudVersionAlreadyLocal
    "La versión descargada pertenece a otro juego.", // CloudVersionOtherGame
    "Pega el contenido de rclone.conf; se guarda en la caja fuerte del sistema y nunca se escribe en config.json.", // CloudCredentialsHint
    "La configuración local aún no existe.", // CloudConfigLocalMissing
    "Configuración subida a Drive.", // CloudConfigPushed
    "Aún no hay configuración en Drive.", // CloudConfigNotOnDrive
    "No se pudo leer la configuración descargada: {error}", // CloudConfigReadDownloadedFailed
    "La configuración en Drive no es válida: {error}", // CloudConfigDriveInvalid
    "La configuración local ya es la más reciente.", // CloudConfigLocalNewest
    "Configuración de Drive aplicada en este equipo.", // CloudConfigApplied
    "configuración (Drive): {error}", // CloudBackupAllConfigError
    "No se pudo acceder a la caja fuerte del sistema: {error}", // SecurityVaultAccessFailed
    "No se pudo guardar la credencial en la caja fuerte: {error}", // SecurityVaultStoreFailed
    "No se pudo leer la credencial de la caja fuerte: {error}", // SecurityVaultReadFailed
    "No se pudo quitar la credencial de la caja fuerte: {error}", // SecurityVaultDeleteFailed
    "La clave de SteamGridDB parece no válida.", // SecuritySgdbKeyInvalid
    "Cadena binaria sin terminador.", // SteamBinUnterminatedString
    "La cadena binaria no es UTF-8 válida.", // SteamBinNotUtf8
    "Entero truncado en el archivo binario.", // SteamBinTruncatedInt
    "Bloque binario anidado demasiado profundo.", // SteamBinNestedTooDeep
    "Tipo binario desconocido 0x{byte}.", // SteamBinUnknownType
    "Archivo binario sin marcador de fin.", // SteamBinNoEndMarker
    "El texto contiene un byte nulo.", // SteamBinNullByte
    "CompatToolMapping no existe en config.vdf.", // SteamCompatToolMissing
    "CompatToolMapping no válido.", // SteamCompatToolInvalid
    "No se pudo crear la carpeta de Steam: {error}", // SteamDirCreateFailed
    "No se pudo guardar shortcuts.vdf: {error}", // SteamShortcutsWriteFailed
    "No se pudo finalizar shortcuts.vdf: {error}", // SteamShortcutsFinishFailed
    "No se encontró el config.vdf de Steam.", // SteamConfigMissing
    "No se pudo leer config.vdf: {error}", // SteamConfigReadFailed
    "Este juego aún no tiene acceso en Steam.", // SteamShortcutMissing
    "No se encontró la instalación de Steam. Indica la ruta en los ajustes.", // SteamInstallNotFound
    "No se encontró ningún perfil de Steam.", // SteamProfileNotFound
    "No se pudo leer shortcuts.vdf: {error}", // SteamShortcutsReadFailed
    "shortcuts.vdf no válido: {error}", // SteamShortcutsInvalid
    "No se pudo pedir a Steam que se cierre: {error}. Ciérrala desde el menú Steam → Salir.", // SteamCloseRequestFailedExitMenu
    "No se pudo pedir a Steam que se cierre: {error}", // SteamCloseRequestFailed
    "No encontré Steam en {path}.", // SteamExeNotFoundAt
    "No se pudo abrir Steam: {error}", // SteamOpenFailed
    "No encontré la instalación de Steam.", // SteamInstallNotFoundShort
    "Steam no se cerró en 30 segundos. Ciérrala desde el menú Steam → Salir y vuelve a abrirla.", // SteamCloseTimeout
    "El ejecutable {path} no existe en este equipo.", // SteamExeMissing
    "Acceso de Steam de {game} recreado a partir de los datos del launcher.", // SteamShortcutRecreated
    "No se seleccionó ningún juego.", // SteamGamesNoneSelected
    "No se encontró el ejecutable de {game}; acceso omitido.", // SteamExeMissingForGame
    "Accesos de Steam actualizados: {added} agregados, {updated} actualizados, {skipped} omitidos.", // SteamShortcutsUpdated
    "No se encontró ningún acceso de GameSync para los juegos seleccionados.", // SteamShortcutsNoneOwned
    "Steam no tiene accesos creados por GameSync.", // SteamShortcutsNoneAtAll
    "Error en el juego {game}: {error}", // CloudBackupGameFailed
    "Error al subir {game} (Drive): {error}", // CloudBackupGameFailedDrive
    "rclone falló: {detail}", // CloudRcloneFailed
    "Configura el remote de rclone, por ejemplo gdrive:.", // CloudRemoteMissing
    "El remote debe incluir el nombre configurado en rclone (ej.: gdrive:).", // CloudRemoteInvalid
    "Otro programa está usando el puerto {port}, que Google exige para el inicio de sesión. Cierra ese programa (o reinicia el equipo) e inténtalo de nuevo.", // CloudPortBusy
    "Google bloqueó temporalmente el inicio de sesión automático (error 403: rate_limit_exceeded). Ese límite es de la aplicación pública que usa rclone, no de tu cuenta. Espera unas horas e inténtalo de nuevo. En Avanzado también puedes usar una configuración propia de rclone si ya tienes una.", // CloudRateLimited
    "No hay ninguna credencial de la nube guardada. Conecta Google Drive o importa una configuración de rclone.", // CloudCredentialsMissing
    "cierre VDF inesperado", // UnexpectedVdfClose
    "clave VDF sin nombre", // VdfKeyWithoutName
    "bloque VDF sin cierre", // VdfUnclosedBlock
    "Manifiesto de Epic ignorado ({path}): {error}", // ScannerEpicManifestSkipped
    "Lista de Legendary ignorada ({path}): {error}", // ScannerLegendarySkipped
    "Caché de Heroic ignorada ({path}): {error}", // ScannerHeroicSkipped
];
