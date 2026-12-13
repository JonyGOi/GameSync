<div align="center">

  <img src="assets/gamesync-icon.svg" width="112" height="112" alt="GameSync" />

  # GameSync

  **Sua biblioteca de jogos inteira, em um só lugar.**

  Aplicativo desktop para Windows e Linux que reúne jogos de vários launchers,
  organiza capas, cria atalhos na Steam e mantém seus saves sincronizados.

  ![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
  ![Rust](https://img.shields.io/badge/Rust-1.77%2B-000000?logo=rust)
  ![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=111)
  ![Versão](https://img.shields.io/badge/versão-1.2.0-b8f35a)
  ![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-b8f35a)

  [Baixar a versão mais recente](https://github.com/JonyGOi/GameSync/releases/latest)

</div>

---

## O que é o GameSync

O GameSync encontra os jogos instalados na máquina, mostra tudo em uma grade única e
cuida das tarefas chatas em volta deles: capas, atalhos na Steam, snapshots de saves,
sincronização em nuvem e backup ZIP. Nada exige privilégios de administrador.

| Recurso | O que faz |
| --- | --- |
| **Biblioteca** | Steam, Epic (Heroic/Legendary), GOG, EA App, Ubisoft Connect, Rockstar Games, Xbox/Game Pass, Battle.net, itch.io e pastas manuais |
| **Descoberta** | Varredura de uma pasta com detecção de jogos e seleção individual antes de adicionar à biblioteca |
| **Artes** | Busca inteligente por nome, pasta e executável; SteamGridDB com fallback público da Steam, GOG e Wikipedia; botão para baixar todas as capas e cópia automática para a grade da Steam |
| **Steam** | Cria e remove atalhos em `shortcuts.vdf`, grava AppID estável, capas, heroes, logos, ícones e configuração de Proton |
| **Saves** | Mapeamento Ludusavi, caminhos Proton/Wine, snapshots locais, restauração por jogo/local e detecção de conflitos |
| **Nuvem** | Login direto no Google Drive ou qualquer remote rclone (Dropbox, OneDrive, S3, WebDAV), com retenção de cinco versões |
| **ZIP** | Exportação e importação offline com `manifest.json`, SHA-256, AES-256 e restauração seletiva |

## Baixar e instalar

Os instaladores ficam em [Releases](https://github.com/JonyGOi/GameSync/releases/latest).

### Windows 10/11

1. Baixe `GameSync_1.2.0_x64-setup.exe` (NSIS) ou o `.msi`.
2. Execute o instalador. A instalação é **por usuário**, sem UAC.
3. Abra o GameSync pelo menu Iniciar.

O WebView2 já vem no Windows 11 e na maioria dos Windows 10 atualizados. Se ele não
estiver presente, o instalador pode baixá-lo; também é possível instalá-lo manualmente
pelo [site da Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).

### Windows portátil (arquivo único)

Baixe `GameSync_1.2.0_x64_portable.exe` e execute de qualquer pasta. Não há instalador,
UAC nem arquivos auxiliares: o executável já contém a interface, o ícone e o rclone.

O modo portátil grava configuração, cache, snapshots, artworks, logs e o rclone extraído
em `GameSync-data\`, ao lado do `.exe`. Para levar seus dados, mova o executável junto
com essa pasta. Sem a pasta, o app começa limpo. A única dependência externa é o
WebView2, presente no Windows 11 e na maioria dos Windows 10 atualizados.

### Bazzite / Fedora Atomic / Linux

**AppImage** (recomendado para Bazzite):

```bash
chmod +x GameSync_1.2.0_amd64.AppImage
./GameSync_1.2.0_amd64.AppImage
```

**Flatpak** (instalação por usuário, sem sudo):

```bash
flatpak install --user GameSync_1.2.0_x86_64.flatpak
flatpak run io.gamesync.desktop
```

O Flatpak pede acesso ao sistema de arquivos para localizar launchers e saves; ele usa a
porta `org.freedesktop.secrets` para o cofre de credenciais. Nenhuma etapa precisa de
`rpm-ostree` ou de camadas no sistema base.

> **Por que não há pacote RPM?** No Bazzite o sistema é imutável. AppImage e Flatpak
> instalam e atualizam sem tocar na base; o `.deb` é gerado para outras distribuições.

## Primeiros passos

1. Abra o app e clique em **Escanear jogos**. A varredura é somente leitura.
2. Se algum jogo estiver fora dos launchers, use **Varrer pasta** e escolha a pasta que
   contém as instalações. Revise os jogos encontrados e marque apenas os que deseja.
3. Use a busca, os filtros por launcher, **Na Steam** e **Com saves**, e a ordenação.
4. Abra um jogo para ver detalhes, escolher arte, criar atalho ou gerenciar saves.
5. Em **Configurações**, configure SteamGridDB, rclone e as opções de backup.

### Varrer uma pasta

A varredura desce até seis níveis, ignora instaladores, redistribuíveis, caches e pastas
de ferramentas como Proton, e agrupa executáveis da mesma instalação em um único jogo.
Ela também reconhece jogos portáteis, pastas da Steam, Epic e GOG, além de estruturas
comuns como `bin/win64`, Unity e Unreal Engine.

1. Clique em **Varrer pasta** no topo da biblioteca.
2. Escolha a pasta que contém os jogos — por exemplo `D:\Games` ou
   `D:\SteamLibrary\steamapps\common`.
3. Confira a lista. Jogos já presentes na biblioteca aparecem desabilitados.
4. Marque os jogos desejados e clique em **Adicionar jogos**.

Os jogos escolhidos entram como pastas manuais e podem ser removidos individualmente em
**Configurações → Pastas manuais**. A varredura não altera nenhum arquivo; os saves são
localizados pelo Ludusavi quando você abre o gerenciador de saves do jogo.

Na primeira execução, o GameSync apresenta os recursos do app, explica o que é a
SteamGridDB e oferece o campo da chave gratuita. A apresentação pode ser reaberta em
**Configurações → Rever apresentação**.

### Artes dos jogos

O botão **Baixar arte automática** procura capa vertical, hero, logo e ícone, aplica no
GameSync e copia para a grade da Steam quando o jogo já tem atalho. Na barra da biblioteca,
**Baixar todas as capas** faz a mesma busca para todos os jogos que ainda estão sem capa e
mostra o progresso jogo a jogo. Ao adicionar um jogo à Steam, essa busca acontece antes
da criação do atalho.

A correspondência não depende só do título exato: o app também usa o nome da pasta de
instalação, o executável e apelidos conhecidos (por exemplo, `GTA5.exe` → *Grand Theft
Auto V*). Se a chave da SteamGridDB não estiver configurada ou não houver resultado,
então busca artes públicas na loja da Steam e, como alternativa, no catálogo da GOG e na
Wikipedia — sem precisar de chave. A busca manual mostra resultados de todas as fontes.

### SteamGridDB

1. Crie uma conta em [steamgriddb.com](https://www.steamgriddb.com/).
2. Abra **Preferences → API** e gere uma chave pessoal.
3. No GameSync, vá em **Configurações → SteamGridDB**, cole a chave e salve.

A chave é opcional. Ela é validada contra a API v2 e fica no **cofre do sistema** (Windows
Credential Manager / Secret Service), nunca em `config.json` ou nos logs.

### Nuvem com rclone

O jeito mais simples é abrir **Configurações → Sincronização com a nuvem** e clicar em
**Entrar com Google**. O navegador abre a autorização do Google e o token fica no cofre
do sistema; o app cria o remote `gamesync-drive:` e ativa a sincronização. Provedor,
remote, pasta, caminho do rclone e credenciais ficam em **Avançado**.

Se o Google responder `403: rate_limit_exceeded`, o limite é do cliente OAuth público do
rclone, não da sua conta. O GameSync explica o erro na tela; aguarde algumas horas e tente
de novo ou importe uma configuração própria do rclone em **Avançado**.

O rclone é incluído nos instaladores oficiais gerados pelo workflow de release. Para
usar outra conta ou provedor, o app também procura `rclone` no `PATH` e em um caminho
informado nas configurações.

1. Em qualquer máquina, rode `rclone config` e crie um remote (por exemplo `gdrive`).
2. No GameSync, escolha o provedor e informe o remote, por exemplo `gdrive:GameSync`.
   O campo aceita `nome:` ou `nome:pasta`.
3. Cole o conteúdo do `rclone.conf` em **Configurações → Credenciais da nuvem**.
4. Ative a sincronização e escolha quantas versões manter (1 a 5).

O `rclone.conf` fica no cofre do sistema. O app cria um arquivo temporário somente durante
a chamada ao rclone e o remove depois. Snapshots sempre são criados antes de um envio ou
restauração. Se houver uma versão mais nova na nuvem, o GameSync bloqueia o envio e pede
confirmação para forçar ou baixar.

## Backup ZIP

Na biblioteca, clique nos checkboxes das capas para selecionar vários jogos. A barra de
seleção oferece **Exportar ZIP**. Para restaurar, use **Importar ZIP** no topo da
biblioteca ou na barra lateral.

**Exportar**

- Gera `manifest.json` com jogos, locais, tamanhos e SHA-256 de cada arquivo.
- Permite proteger o ZIP com AES-256 e uma senha de pelo menos 4 caracteres.
- Inclui os arquivos em `files/{jogo}/{local}/...`.

**Importar**

- Mostra uma prévia com jogos instalados, locais encontrados e tamanho.
- Permite restaurar somente alguns jogos ou locais.
- Antes de sobrescrever, cria um snapshot local chamado **Antes de importar ZIP**.
- Recusa caminhos absolutos, `..`, arquivos fora do staging, hashes incorretos, ZIPs
  truncados, senhas erradas e arquivos acima dos limites (4 GB por arquivo, 16 GB e
  100.000 arquivos por backup).

Os limites e a verificação de hash são aplicados durante a extração, não apenas na
leitura do manifesto. O destino é sempre um local de save reconhecido na máquina atual;
caminhos arbitrários do manifesto não são usados.

## Testes

```bash
cargo test --manifest-path src-tauri/Cargo.toml
npm run typecheck
npm run build
```

A suíte cobre, entre outros:

- normalização de nomes e caminhos do manifesto Ludusavi;
- conversão de caminhos Windows ↔ Proton/Wine;
- detecção de conflito e retenção das cinco versões na nuvem;
- AppID, nomes de capa e escrita segura de `shortcuts.vdf`;
- remoção de atalhos pertencentes ao GameSync;
- round-trip completo do ZIP, restauração seletiva e local de arquivo;
- hash corrompido, senha errada, ZIP sem manifesto e path traversal;
- limites de versão e persistência da configuração.

## Desenvolvimento

Pré-requisitos: Node.js 20+, Rust 1.77+, e as dependências do Tauri 2.

```bash
npm install
npm run tauri dev
```

O Vite sobe em `http://localhost:1420`. Sem o runtime do Tauri, o frontend abre em
**modo demonstração** com jogos fictícios — útil para revisar a interface no navegador.

### Linux / Bazzite

Para compilar no Fedora/Bazzite, instale as dependências de desenvolvimento:

```bash
sudo rpm-ostree install webkit2gtk4.1-devel gtk3-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel
sudo rpm-ostree apply-live
```

Ou compile dentro de um [Distrobox](https://distrobox.it/) Fedora para não alterar a base.

### Build de produção

```bash
npm run tauri build
```

Artefatos em `src-tauri/target/release/bundle/`:

- Windows: `nsis/GameSync_1.2.0_x64-setup.exe`, `msi/GameSync_1.2.0_x64_pt-BR.msi` e o portátil `GameSync_1.2.0_x64_portable.exe`;
- Linux: `appimage/GameSync_1.2.0_amd64.AppImage` e `deb/GameSync_1.2.0_amd64.deb`.

Para gerar apenas o executável portátil (Windows, com `rclone.exe` em
`src-tauri/resources/`):

```bash
npm run build:portable
```

O resultado fica em `src-tauri/target/release/gamesync.exe`; o CI o publica renomeado
como `GameSync_1.2.0_x64_portable.exe`.

O workflow `.github/workflows/release.yml` compila Windows (instaladores e portátil),
AppImage, `.deb` e Flatpak,
baixa o rclone de cada plataforma e publica tudo em uma release quando uma tag `v*` é
enviada. Para gerar o Flatpak localmente:

```bash
flatpak-builder --user --force-clean --repo=flatpak-repo build-dir flatpak/io.gamesync.desktop.yml
flatpak build-bundle flatpak-repo GameSync_1.2.0_x86_64.flatpak io.gamesync.desktop
```

Copie o binário para `flatpak/gamesync`, o rclone para `flatpak/rclone` e o ícone para
`flatpak/icon.png` antes de rodar o comando (o CI faz isso automaticamente).

## Onde ficam os dados

| Dado | Windows | Linux |
| --- | --- | --- |
| Configuração | `%APPDATA%\io.gamesync.desktop\config.json` | `~/.config/io.gamesync.desktop/config.json` |
| Snapshots | `%APPDATA%\io.gamesync.desktop\saves\versions` | `~/.local/share/io.gamesync.desktop/saves/versions` |
| Logs | `%LOCALAPPDATA%\io.gamesync.desktop\logs\gamesync.log` | `~/.local/share/io.gamesync.desktop/logs/gamesync.log` |
| Segredos | Credential Manager | Secret Service |

No Flatpak, esses caminhos ficam sob `~/.var/app/io.gamesync.desktop/`. No Windows
portátil, tudo fica em `GameSync-data\` ao lado do executável.

## Arquitetura

```text
src/                       React 19 + TypeScript + Vite
  components/              biblioteca, detalhes, saves, ZIP, configurações
  lib/api.ts               pontes Tauri e fallback de demonstração
  types.ts                 tipos compartilhados e metadados dos launchers
src-tauri/src/
  commands.rs              comandos Tauri
  config.rs                configuração versionada com escrita atômica
  archive.rs               ZIP, manifesto, hashes e importação segura
  saves/                   Ludusavi, snapshots, restauração e rclone
  games/                   modelo, VDF, deduplicação e scanners
  steam_shortcuts.rs       shortcuts.vdf e AppIDs
  security.rs              cofre do sistema
flatpak/                   manifesto, desktop file e metainfo
.github/workflows/         builds Windows/Linux + release
```

Cada scanner é independente: uma falha em um launcher vira um aviso e não derruba os
demais. Os caminhos são canonicalizados, deduplicados e recebem um ID SHA-256 estável.

## Segurança

- Nenhuma operação exige administrador.
- A janela usa Content Security Policy restrita e somente o CDN de imagens da Steam é
  permitido externamente.
- Escritas na Steam são feitas com confirmação e backup do `shortcuts.vdf`.
- Segredos ficam no cofre nativo; o `config.json` nunca contém chaves ou senhas.
- ZIP: AES-256 opcional, SHA-256 por arquivo, proteção contra traversal e zip bomb, e
  snapshots automáticos antes da restauração.
- Logs não registram credenciais nem conteúdo de saves.

## Idiomas

O GameSync fala **português (Brasil), inglês e espanhol**. Na primeira abertura ele
pega o idioma do sistema operacional — `GetUserDefaultLocaleName` no Windows,
`AppleLocale` no macOS, `LC_ALL`/`LC_MESSAGES`/`LANG` no Linux — e cai no inglês se o
idioma não estiver na lista. Qualquer variante de português vira `pt-BR`.

Dá para trocar à mão em **Configurações → Idioma**; a escolha é salva no
`config.json` (`language`) e vale nas próximas vezes. Sem escolha salva, ele volta a
seguir o sistema — ou seja, leve a mesma configuração para outro computador e a
interface já abre no idioma de lá.

A tradução cobre a interface **e** as mensagens do backend: os erros do Rust saem do
mesmo catálogo (298 mensagens × 3 idiomas), então nada aparece em português para quem
usa o app em inglês ou espanhol.

## Atalhos na Steam

O GameSync grava o `shortcuts.vdf` direto na pasta do perfil e por isso precisa acertar
três detalhes do formato binário; qualquer um deles faz a Steam ignorar o arquivo inteiro
e apagá-lo na abertura seguinte, sem aviso (`LoadShortcuts: failed to load shortcut file`).

1. **Pasta do perfil.** A Steam usa `userdata/<accountID>` (o SteamID de 64 bits menos
   `76561197960265728`), não `userdata/<SteamID64>`. Ao gravar na pasta errada o atalho
   nunca aparece.
2. **Byte de fim do mapa raiz.** O arquivo precisa terminar em `08`; esse byte fecha o
   mapa raiz, depois dos `08` que fecham a lista de atalhos e o `tags` de cada um. O
   arquivo que a Steam grava com um atalho de 336 bytes termina em `08 08 08 08`.
3. **`tags` e `sortas`.** Cada atalho leva `sortas` vazio (string) e `tags` como mapa
   vazio; antes a versão 1.3.12 gravava texto dentro de `tags` e omitia `sortas`.

### O aviso para reiniciar a Steam

A Steam só lê o `shortcuts.vdf` quando abre. Por isso, ao gravar um atalho com ela
rodando, o GameSync mostra um **aviso vermelho no canto inferior direito** com o botão
**Reiniciar**. Nada acontece sozinho: dá para adicionar vários jogos e reiniciar uma vez
só no final. O aviso tem um `×` para dispensar e some quando a Steam é reiniciada.

## Limitações conhecidas

- A sincronização em nuvem requer rclone e um remote configurado; o login OAuth é feito
  pelo próprio rclone.
- Xbox/Game Pass é detectado por pastas `XboxGames` em unidades fixas; jogos com
  proteção especial do Windows podem não expor executável ou saves.
- A importação só restaura para jogos instalados e locais reconhecidos na máquina atual.
- Metadados de save são baseados no manifesto Ludusavi; jogos muito novos podem precisar
  de atualização do manifesto em **Configurações**.

## Licença

Projeto pessoal. Todos os direitos reservados.