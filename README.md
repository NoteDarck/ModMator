# ModMator

Aplicativo offline em Rust para exportar recortes de saves do Minecraft como cenário `.schematic` que o Mine-imator importa. O simulador oferece seleção por arrasto no mapa superior, prévia 3D e leitura de saves modernos (incluindo chunks 1.18+ e paletas 1.16+). Para blocos de mods, o ModMator também exporta modelos `.mimodel` e texturas a partir dos `.jar` disponíveis.

## Como usar

O passo a passo completo (com dicas e problemas comuns) está em [GUIA.md](GUIA.md). Resumo:

1. **Decore no Minecraft.** Monte a parte do mundo que vai usar no Minecraft Java Edition, salve e saia. A pasta do save (com `region/*.mca`) fica em `%APPDATA%\.minecraft\saves\<mundo>` no Windows, `~/.minecraft/saves/<mundo>` no Linux ou `~/Library/Application Support/minecraft/saves/<mundo>` no macOS.
2. **Separe os mods.** Crie uma pasta e coloque nela os `.jar` dos mods com os blocos que quer importar. Para o visualizador colorir os blocos vanilla, copie também o `.jar` da versão do Minecraft.
3. **Abra o ModMator** (o atalho do Menu Iniciar, o `.AppImage`/`.deb`/`.rpm`/`.tar.gz` no Linux ou o `ModMator.app` no macOS). A janela abre maximizada; **F11** alterna tela cheia. Use **Detectar Minecraft automaticamente** para localizar o save e os JARs sem preencher os caminhos manualmente.
4. **Escolha o recorte:** use os tamanhos rápidos, **Spawn do mundo** ou **Posição do jogador**. Também é possível informar os cantos x,y,z na aba Importar.
5. **Confira no Visualizador:** clique em **Carregar terreno**. No mapa superior, arraste entre dois cantos para reduzir a seleção; o volume é carregado novamente. Arraste sobre a prévia 3D para girar e use a roda para aproximar.
6. **Exporte:** escolha um nome de saída terminado em `.schematic` e clique em **Executar importação**.
7. **Abra no Mine-imator:** importe o `.schematic` como Scenery. Modelos de mods saem em uma pasta ao lado; consulte o manifesto JSON para ver os modelos/texturas e blocos que não foram encontrados.

### Visualizador de terreno

O simulador mostra o recorte em mapa superior e em 3D. Arraste no mapa para escolher a área horizontal; a altura Y é preservada. Quando o save contém `level.dat`, o ModMator lê sua versão, dimensão, tempo, spawn e posição do jogador; spawn e jogador aparecem como marcadores na prévia 3D quando estão dentro da área visível. O resumo da exportação mostra as dimensões, quantidade estimada de blocos, blocos visualizados e texturas ausentes. Cada bloco recebe a cor média da textura encontrada nos `.jar`; blocos sem textura aparecem com uma cor gerada. A prévia 3D pode ser girada e aproximada.

Os últimos caminhos, limites e arquivo de saída são lembrados em `.modmator-session.json` no diretório pessoal do usuário, podendo ser apagados pelo botão **Limpar caminhos**.

### Linha de comando

```bash
modmator scan \
  --world ./meu_mundo \
  --mods ./mods \
  --min=-20,60,-20 \
  --max=20,80,20 \
  --output ./cena_mobiliada.schematic
```

O programa aceita saves reais do Minecraft Java (`region/*.mca` dentro da pasta do mundo), além de `blocks.json` (`{id,state,x,y,z}`) ou `blocks.csv` (`id,x,y,z`) para testes. A saída é NBT comprimido no formato Sponge Schematic v1, com dimensões e paleta de blocos/estados, em vez de uma chave JSON privada que o Mine-imator não lê.

**Limite dos blocos de mods:** o `.schematic` carrega IDs e estados, mas o Mine-imator só desenha blocos para os quais sua própria instalação conhece os assets. O ModMator extrai uma textura representativa e gera um modelo cúbico `.mimodel` para cada bloco de mod encontrado, junto com `*_mod_models.json`. Esses modelos são arquivos separados e precisam ser importados como modelos individuais ou disponibilizados à instalação do Mine-imator; o formato `.schematic` não tem um mecanismo para associá-los automaticamente aos novos IDs. O manifesto também lista IDs sem modelo/textura nos `.jar` fornecidos.

## Instalação

Os instaladores prontos são publicados na página de [Releases](https://github.com/NoteDarck/ModMator/releases) para Windows 64-bit, Linux 64-bit, macOS Intel e macOS Apple Silicon. Todos seguem o mesmo padrão: o programa fica numa pasta `modmator` (ou `ModMator.app` no macOS), com atalho no menu quando o sistema tem menu.

| Sistema | Arquivo | Onde fica depois de instalar |
| --- | --- | --- |
| Windows | `.msi` | `C:\Program Files\modmator\modmator.exe` e atalho no Menu Iniciar |
| Windows | `.zip` | pasta `modmator/` (execute `modmator.exe` de dentro dela) |
| Linux | `.deb` ou `.rpm` | `/usr/bin/modmator`, atalho no menu de aplicativos, ícone e documentação em `/usr/share/doc/modmator` |
| Linux | `.AppImage` | arquivo único, sem instalação; o atalho e o ícone vão no próprio pacote |
| Linux | `.tar.gz` | pasta `modmator/`; rode `./install.sh` dentro dela (veja abaixo) |
| macOS | `.pkg` | `ModMator.app` em `/Applications` |
| macOS | `.dmg` | arraste `ModMator.app` para a pasta Aplicativos |
| macOS | `.tar.gz` | pasta `ModMator.app` |

No Windows, prefira o instalador `.msi`. Em Debian/Ubuntu use o `.deb`; em Fedora/RHEL o `.rpm`; em Arch/CachyOS use o `.tar.gz` com `./install.sh` ou o `.AppImage`. No macOS, abra o `.pkg` para instalar ou o `.dmg` para arrastar o aplicativo.

No Windows o aplicativo é compilado como programa gráfico: atalho, `.msi` e duplo clique abrem só a janela, sem terminal. Quando chamado pelo terminal (`modmator scan ...` ou `modmator --help`), ele usa o console do próprio terminal para mostrar o texto. No Linux e no macOS isso já acontece naturalmente (atalho com `Terminal=false` e o `ModMator.app`).

O pacote `.tar.gz` do Linux traz um script de instalação que usa os mesmos caminhos do `.deb`/`.rpm`:

```bash
tar -xzf modmator-v0.4.0-linux-x86_64.tar.gz
cd modmator
./install.sh            # instala só para o usuário em ~/.local (bin, atalho, ícone e docs)
./install.sh --system   # instala para todos em /usr/local (pede sudo se necessário)
./install.sh --uninstall  # remove os arquivos instalados
```

### Nada aparece ao abrir o AppImage no Linux

O AppImage precisa ter permissão de execução (`chmod +x modmator-*-linux-x86_64.AppImage`) e, em sistemas sem FUSE, pode ser extraído e executado com `./modmator-*-linux-x86_64.AppImage --appimage-extract-and-run`. Como o AppImage não depende do FUSE para abrir a janela uma vez extraído, prefira também o `.tar.gz` ou o `.deb` se o AppImage não iniciar. Rode pelo terminal para ver os diagnósticos:

```bash
./modmator gui
./modmator scan --world ./teste/world --mods ./teste/mods \
  --min=-20,60,-20 --max=20,80,20 \
  --output ./teste/cena.schematic
```

## Como foi criado

### Visão geral

O ModMator é um aplicativo offline em Rust (edition 2021). Ele lê saves Minecraft Java e exporta um cenário gzip-NBT Sponge Schematic v1, além de gerar assets `.mimodel` separados quando encontra blocos de mods nos JARs fornecidos.

O fluxo de uma importação:

1. **Leitura do mundo** (`src/anvil.rs`, `src/main.rs`) — se a pasta do mundo tem `region/`, o leitor percorre as regiões `.mca`, descomprime os chunks, lê as paletas de blocos NBT (modernas e legadas) e filtra pelos limites; senão lê `blocks.json` ou `blocks.csv`.
2. **Cenário** (`src/schematic.rs`) — grava dimensões, paleta e blocos em NBT gzip Sponge Schematic v1, com o ordenamento de dados esperado pelo leitor de Scenery do Mine-imator.
3. **Assets modded** (`src/mod_models.rs`) — procura blockstates, modelos e texturas nos JARs, cria modelos cúbicos `.mimodel` e PNGs representativos e grava um manifesto. Esses arquivos são assets separados; o `.schematic` não os registra automaticamente.
4. **Visualizador** (`src/preview.rs`) — monta faces visíveis, busca cores médias de texturas nos JARs e fornece a prévia 3D. A interface também apresenta um mapa superior para ajustar o recorte arrastando.
5. **Interface** (`src/gui.rs`) — egui/eframe 0.29 com abas Importar e Visualizador, presets de recorte, seleção por arrasto, progresso e log. A exportação roda em segundo plano chamando o comando `scan`.

### Estrutura do repositório

| Caminho | Conteúdo |
| --- | --- |
| `src/main.rs` | CLI (clap), leitura de entradas e pipeline de exportação |
| `src/anvil.rs` | Leitor de regiões `.mca`, chunks e paletas NBT |
| `src/schematic.rs` | Writer gzip-NBT Sponge Schematic v1 |
| `src/mod_models.rs` | Exportação de modelos `.mimodel`, texturas e manifesto |
| `src/preview.rs` | Malha e cores do simulador de terreno |
| `src/gui.rs` | Interface gráfica (egui/eframe) |
| `assets/` | Ícone (`modmator-icon.png`, `modmator.ico`) e fontes embutidas |
| `packaging/` | Atalho `.desktop`, script `install.sh` do Linux e `Info.plist` do app macOS |
| `wix/main.wxs` | Manifesto do instalador `.msi` (pasta `modmator`, atalho no Menu Iniciar, ícone) |
| `.github/workflows/release.yml` | Build e publicação dos instaladores a cada tag `vX.Y.Z` |
| `GUIA.md` | Guia de uso passo a passo |

### Dependências principais

- `clap` 4 — linha de comando;
- `eframe`/`egui` 0.29 — interface gráfica; `rfd` — diálogos de arquivo; `image` — ícone e leitura de texturas;
- `fastanvil`/`fastnbt` — regiões Anvil e NBT; `zip` — leitura dos `.jar`;
- `serde`/`serde_json` — serialização NBT/JSON; `walkdir` — varredura das pastas;
- `anyhow` — tratamento de erros; `tempfile` nos testes.

### Empacotamento

Os instaladores são gerados pelo workflow `.github/workflows/release.yml` quando uma tag `vX.Y.Z` é enviada ao GitHub (a versão vem do `Cargo.toml`):

- **Linux** (Ubuntu 22.04): `cargo build --release`, `cargo deb`, `cargo generate-rpm`, AppImage montado com `appimagetool` e um `.tar.gz` com `install.sh`. O `.deb`, o `.rpm` e o AppImage usam o mesmo `packaging/modmator.desktop` e o mesmo ícone.
- **Windows**: `cargo wix` gera o `.msi` a partir de `wix/main.wxs` (instala em `Program Files\modmator`, cria atalho no Menu Iniciar e tem ícone próprio), e um `.zip` portátil.
- **macOS** (Intel e Apple Silicon): monta `ModMator.app` com `Info.plist`, ícone `.icns` gerado do PNG, assinatura ad-hoc, `pkgbuild` (instala em `/Applications`), `.dmg` com atalho para Aplicativos e `.tar.gz`.
- **Publish**: baixa os artefatos dos três jobs e publica a release do GitHub com os 12 arquivos.

### Testes

```bash
cargo test
```

Os testes unitários cobrem leitura de coordenadas, limites, estrutura do cenário gzip-NBT e leitura de paletas/regiões Anvil.

### Histórico

O projeto começou como um importador de conteúdo para projetos `.miproject`. O pipeline atual exporta arquivos `.schematic` que o leitor de cenários do Mine-imator reconhece. A interface inclui prévia 3D, seleção de recorte por mapa e exportação de assets modded separados.

## Desenvolvimento

```bash
cargo run -- scan --help
cargo run -- gui
```

## Licença e créditos

Código sob a licença Apache-2.0 (veja `LICENSE`). As fontes embutidas Inter e JetBrains Mono seguem a SIL Open Font License, com os textos em `assets/fonts/`.
