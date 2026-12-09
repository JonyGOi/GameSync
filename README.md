<div align="center">

  <img src="assets/gamesync-icon.svg" width="112" height="112" alt="GameSync" />

  # GameSync

  **Sua biblioteca de jogos inteira, em um só lugar.**

  Aplicativo desktop para Windows e Linux que reúne jogos de vários launchers,
  organiza a biblioteca local e prepara o caminho para capas, atalhos na Steam e
  sincronização de saves.

  ![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
  ![Rust](https://img.shields.io/badge/Rust-1.77%2B-000000?logo=rust)
  ![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=111)
  ![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-b8f35a)

</div>

---

## Status do projeto

> **Etapa 1 concluída:** descoberta de jogos, leitura de manifestos e biblioteca local.

O GameSync está sendo entregue em etapas. As integrações de capas, atalhos da Steam,
sincronização em nuvem, backup ZIP e empacotamento ainda **não** fazem parte desta build.
A interface já mostra esses recursos como bloqueados para deixar o escopo explícito.

| Etapa | Escopo | Status |
| :---: | --- | :---: |
| 1 | Varredura de launchers, deduplicação, biblioteca e pastas manuais | **Concluída** |
| 2 | SteamGridDB, galerias de imagens e atalhos na Steam | Planejada |
| 3 | Sincronização de saves com rclone e nuvem | Planejada |
| 4 | Exportação/importação ZIP e backups seletivos | Planejada |
| 5 | Proton/Wine, conflitos e demais provedores | Planejada |
| 6 | Criptografia, empacotamento e suíte completa de testes | Planejada |

## O que já funciona

- **Steam:** lê `libraryfolders.vdf`, encontra bibliotecas adicionais e interpreta os
  arquivos `appmanifest_*.acf`. Funciona com Steam nativa e instalações Flatpak/Snap no Linux.
- **Epic Games:** lê os manifestos `.item` em `ProgramData\Epic\EpicGamesLauncher\Data\Manifests`.
- **Heroic Games Launcher:** lê os caches `legendary_library.json`, `gog_library.json` e
  `sideload_apps.json`, incluindo o caminho Flatpak `~/.var/app/com.heroicgameslauncher.hgl`.
- **Legendary:** lê `~/.config/legendary/installed.json`.
- **GOG, EA App, Ubisoft Connect e Battle.net:** detecta instalações pelo Registro do Windows
  (32 e 64 bits). O Battle.net também usa pastas conhecidas como fallback.
- **Xbox / Game Pass:** varre `A:\XboxGames` até `Z:\XboxGames`.
- **itch.io:** cobre instalação padrão no Windows, Linux e Flatpak.
- **Pastas manuais:** adicione qualquer diretório pelo seletor nativo; os jogos entram na
  mesma biblioteca e podem ser removidos depois.
- **Deduplicação:** o mesmo caminho encontrado por fontes diferentes aparece uma única vez,
  priorizando o launcher real em vez de uma pasta manual.
- **Busca e filtros:** pesquise por nome, launcher, ID externo ou caminho e filtre por loja.
- **Detalhes do jogo:** capa (quando disponível), launcher, executável, ID externo e caminho
  de instalação com cópia para a área de transferência.
- **Avisos de varredura:** falhas de leitura são mostradas sem interromper a biblioteca.

A varredura é **somente leitura**. O GameSync não modifica arquivos de jogos nem diretórios
de launchers nesta etapa.

## Capturas

A interface usa tema escuro, acento verde-limão e uma grade de capas 2:3. Jogos sem imagem
recebem uma capa gerada deterministicamente a partir do nome, sem depender de rede.

## Requisitos

### Windows

- Windows 10 ou 11 (x64).
- [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) — já incluído no
  Windows 11 e na maioria dos Windows 10 atualizados.
- Para desenvolver: [Node.js 20+](https://nodejs.org/), [Rust 1.77+](https://rustup.rs/) e
  Visual Studio Build Tools com **Desktop development with C++**.

O aplicativo roda sem privilégios de administrador.

### Linux

Testado com Fedora e pensado para **Bazzite / Fedora Atomic**. Instale as dependências de
compilação do Tauri 2:

```bash
# Fedora / Bazzite (camada imutável: reinicie depois)
sudo rpm-ostree install webkit2gtk4.1-devel gtk3-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel
sudo rpm-ostree apply-live
```

Em Fedora Workstation ou outra distro com DNF:

```bash
sudo dnf install webkit2gtk4.1-devel gtk3-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel
```

Se preferir não alterar o sistema base do Bazzite, compile dentro de um
[Distrobox](https://distrobox.it/) Fedora. O binário final continua rodando no host.

## Desenvolvimento

```bash
npm install
npm run tauri dev
```

O Vite sobe em `http://localhost:1420` e o Tauri abre a janela nativa. Para abrir apenas a
interface no navegador, use `npm run dev`. Nesse modo, dados de demonstração substituem os
scanners nativos.

### Verificações

```bash
npm run build                         # TypeScript + bundle de produção
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
```

### Build de produção

```bash
npm run tauri build
```

Artefatos gerados em `src-tauri/target/release/bundle/`:

- Windows: instalador NSIS `GameSync_0.1.0_x64-setup.exe` e MSI.
- Linux: `.deb`, `.rpm` e AppImage.

## Onde ficam os dados

Configuração (pastas manuais e versão do schema):

| Sistema | Caminho |
| --- | --- |
| Windows | `%APPDATA%\io.gamesync.desktop\config.json` |
| Linux | `~/.config/io.gamesync.desktop/config.json` |

Logs do aplicativo ficam no diretório de logs da plataforma, gerenciado pelo
`tauri-plugin-log`. Credenciais de nuvem e SteamGridDB serão guardadas no cofre do sistema
nas etapas seguintes — nunca em `config.json`.

## Como a descoberta funciona

Cada scanner é independente e devolve jogos + avisos. Depois da varredura, o GameSync:

1. normaliza e canonicaliza os caminhos de instalação;
2. gera um ID estável com SHA-256 do launcher + caminho;
3. remove duplicatas, preferindo lojas reais a pastas manuais;
4. ordena a biblioteca por nome.

Uma falha em um launcher não derruba os demais. O relatório inclui `scannedAt`,
`manualFolders`, `games` e `warnings`.

## Estrutura

```text
src/                       React + TypeScript
  components/              Sidebar, cards, detalhes, configurações
  lib/api.ts               pontes Tauri e fallback de demonstração
  types.ts                 tipos compartilhados e metadados dos launchers
src-tauri/src/
  commands.rs              comandos Tauri
  config.rs                configuração atômica em JSON
  games/                   modelo, VDF, deduplicação e scanners
  games/scanners/          Steam, Epic, Heroic, GOG, EA, Ubisoft, Xbox...
src-tauri/capabilities/    permissões mínimas do Tauri
assets/                    ícone-fonte do aplicativo
```

## Próximas etapas

### SteamGridDB (etapa 2)

A chave será configurada em **Configurações → SteamGridDB** e validada contra a API v2.
Para obter uma chave: entre em [steamgriddb.com](https://www.steamgriddb.com/), abra
**Preferences → API** e gere um token pessoal. A chave ficará no cofre do sistema e não
será gravada em texto puro nem enviada para terceiros.

A etapa 2 também adicionará busca de jogos, galerias de grids/heroes/logos/icons, filtros,
cache local, escolha automática da melhor arte, escrita segura de `shortcuts.vdf` e suporte
a Proton nos atalhos.

### Sincronização e ZIP (etapas 3 e 4)

A sincronização usará rclone embutido para Google Drive, Dropbox, OneDrive, S3 e WebDAV,
com mapeamento de saves via manifestos Ludusavi e caminhos Proton/Wine. Cinco versões por
arquivo, resolução de conflitos e seleção por jogo/local serão incluídas.

O backup ZIP terá `manifest.json`, SHA-256 por arquivo, AES-256 opcional, proteção contra
path traversal e zip bombs, backups automáticos e restauração seletiva. Os botões
**Exportar ZIP** e **Importar ZIP** ficarão na barra superior da biblioteca.

## Segurança

- Nenhuma operação de escrita em jogos ou launchers nesta etapa.
- Caminhos manuais são validados e canonicalizados antes de entrar na configuração.
- A janela usa uma Content Security Policy restrita; apenas o CDN de capas da Steam é
  permitido como origem externa de imagem.
- Segredos serão armazenados no cofre nativo do sistema (Windows Credential Manager /
  Secret Service no Linux), com fallback criptografado somente quando necessário.

## Licença

Projeto pessoal em desenvolvimento. Todos os direitos reservados.
