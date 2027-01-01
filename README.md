# ModMator

Aplicativo offline em Rust para levar blocos de mods do Minecraft para projetos do Mine-imator: lê o mundo salvo (regiões Anvil ou `blocks.json`/`blocks.csv`), resolve os blocos pelos arquivos `.jar` dos mods, mostra o recorte em 3D antes de importar e injeta tudo num projeto `.miproject`. O ModMator não recompila nem modifica o Mine-imator: ele copia o projeto base e adiciona um nó `modmator` com os blocos.

![Tela da aba Importar do ModMator](docs/tela-importar.png)

## Como usar

O passo a passo completo (com dicas e problemas comuns) está em [GUIA.md](GUIA.md). Resumo:

1. **Decore no Minecraft.** Monte a parte do mundo que vai usar no Minecraft Java Edition, salve e saia. A pasta do save (com `region/*.mca`) fica em `%APPDATA%\.minecraft\saves\<mundo>` no Windows, `~/.minecraft/saves/<mundo>` no Linux ou `~/Library/Application Support/minecraft/saves/<mundo>` no macOS.
2. **Separe os mods.** Crie uma pasta e coloque nela os `.jar` dos mods com os blocos que quer importar. Para o visualizador colorir os blocos vanilla, copie também o `.jar` da versão do Minecraft.
3. **Abra o ModMator** (o atalho do Menu Iniciar, o `.AppImage`/`.deb`/`.rpm`/`.tar.gz` no Linux ou o `ModMator.app` no macOS). A janela abre maximizada; **F11** alterna tela cheia.
4. **Preencha a aba Importar:** pasta do mundo, pasta dos mods, projeto base `.miproject`, arquivo de saída e os limites mínimo/máximo em x,y,z (só entram blocos dentro do intervalo).
5. **Confira no Visualizador** (opcional, mas recomendado): aba **Visualizador** → **Carregar terreno**. Arraste para girar, use a roda do mouse para aproximar.
6. **Importe:** aba **Importar** → **Executar importação**. O log e a barra de progresso aparecem na própria janela.
7. **Abra no Mine-imator** o projeto gravado no caminho de Saída.

### Visualizador de terreno

O simulador de terreno desenha o recorte em 3D antes de você importar. Cada bloco recebe a cor média da textura encontrada nos `.jar`; blocos sem textura aparecem com uma cor gerada e são contados no aviso. A montagem de um mundo de teste com 11.569 blocos leva menos de 0,1 s e a cena pode ser girada e aproximada à vontade.

![Aba Visualizador com uma cena de teste](docs/tela-visualizador.png)

![Aba Visualizador com um recorte maior, 11.569 blocos](docs/tela-visualizador-mundo.png)

### Linha de comando

```bash
modmator scan \
  --world ./meu_mundo \
  --mods ./mods \
  --min=-20,60,-20 \
  --max=20,80,20 \
  --base-project ./cena_base.miproject \
  --output ./cena_mobiliada.miproject
```

Opcionalmente `--config ./modmator.toml`; veja `modmator.toml.example` para classificar prefixos de blocos que devem virar blocos interativos (`interactive = ["create:", "immersive:"]`).

O programa aceita saves reais do Minecraft Java (`region/*.mca` dentro da pasta do mundo, com regiões Anvil, chunks comprimidos e paletas de blocos NBT modernas e legadas), filtrando os blocos pelos limites informados. Para testes simples também aceita `blocks.json` (lista de objetos `{id,state,x,y,z}`) ou `blocks.csv` (`id,x,y,z`) dentro de `--world`. Blocos sem blockstate encontrado recebem `modmator:missing_proxy` e são listados em `missing_models.json` sem interromper a execução. Antes de gravar a saída, o projeto base é copiado para `.modmator_backups/` ao lado do arquivo de saída; blocos com `facing` horizontal (`north`, `east`, `south`, `west`) entram com a rotação Y correspondente.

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
tar -xzf modmator-v0.3.0-linux-x86_64.tar.gz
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
  --base-project ./teste/cena_base.miproject \
  --output ./teste/cena_mobiliada.miproject
```

## Como foi criado

### Visão geral

O ModMator nasceu como uma CLI offline em Rust (edition 2021) para resolver um problema específico: o Mine-imator não importa os blocos de mods do Minecraft, então o programa lê o mundo salvo e os assets dos `.jar` e escreve os blocos dentro do JSON do projeto do Mine-imator. Depois vieram a interface gráfica (egui/eframe), o leitor de regiões Anvil, o visualizador 3D e os instaladores nativos gerados no GitHub Actions.

O fluxo de uma importação:

1. **Leitura do mundo** (`src/anvil.rs`, `src/main.rs`) — se a pasta do mundo tem `region/`, o leitor percorre as regiões `.mca`, descomprime os chunks, lê as paletas de blocos NBT (modernas e legadas) e filtra pelos limites; senão lê `blocks.json` ou `blocks.csv`.
2. **Resolução de assets** (`src/main.rs`) — para cada id de bloco procura `assets/<mod>/blockstates/<nome>.json` dentro dos `.jar` da pasta de mods e mantém um cache local em `.modmator_cache/`.
3. **Sanitização** (`src/sanitize.rs`) — copia o projeto base para `.modmator_backups/` antes de qualquer escrita e normaliza a rotação Y de blocos com `facing` horizontal.
4. **Injeção** (`src/main.rs`) — adiciona ao JSON do projeto base o nó `modmator` com as listas `static` e `interactive`; cada bloco vira `{id, position, rotation, state, model}`. Blocos sem blockstate entram como `modmator:missing_proxy` e vão para `missing_models.json`.
5. **Visualizador** (`src/preview.rs`) — monta uma malha com as faces visíveis (descarta faces vizinhas a outros blocos), busca a cor média das texturas de cada bloco nos `.jar` e entrega a malha para a aba Visualizador da interface, que projeta e ordena as faces a cada quadro.
6. **Interface** (`src/gui.rs`) — janela feita com egui/eframe 0.29: tema escuro, fontes Inter e JetBrains Mono embutidas (licenças SIL OFL em `assets/fonts/`), abas Importar e Visualizador, barra de progresso e log. A importação roda em segundo plano chamando o próprio executável com `scan` para mostrar o progresso no log.

### Estrutura do repositório

| Caminho | Conteúdo |
| --- | --- |
| `src/main.rs` | CLI (clap), leitura do mundo, resolução de assets e injeção no projeto |
| `src/anvil.rs` | Leitor de regiões `.mca` (Anvil) e paletas NBT |
| `src/sanitize.rs` | Backup do projeto base e normalização de rotações |
| `src/preview.rs` | Malha e cores do simulador de terreno |
| `src/gui.rs` | Interface gráfica (egui/eframe) |
| `assets/` | Ícone (`modmator-icon.png`, `modmator.ico`) e fontes embutidas |
| `packaging/` | Atalho `.desktop`, script `install.sh` do Linux e `Info.plist` do app macOS |
| `wix/main.wxs` | Manifesto do instalador `.msi` (pasta `modmator`, atalho no Menu Iniciar, ícone) |
| `docs/` | Capturas usadas neste README |
| `.github/workflows/release.yml` | Build e publicação dos instaladores a cada tag `vX.Y.Z` |
| `GUIA.md` | Guia de uso passo a passo |

### Dependências principais

- `clap` 4 — linha de comando;
- `eframe`/`egui` 0.29 — interface gráfica; `rfd` — diálogos de arquivo; `image` — ícone e leitura de texturas;
- `fastanvil`/`fastnbt` — regiões Anvil e NBT; `zip` — leitura dos `.jar`;
- `serde`/`serde_json`/`toml` — JSON e configuração; `walkdir` — varredura das pastas; `rayon` — paralelismo na resolução de assets;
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

Os testes unitários cobrem leitura de coordenadas, limites, injeção de blocos e rotação, normalização de `facing`, backup do projeto base e leitura de paletas/regiões Anvil.

### Histórico

O projeto começou com o pipeline de importação (leitura, resolução de assets e injeção) e a camada de sanitização; depois ganhou a interface gráfica, o suporte a mundos Anvil com progresso, os instaladores para os três sistemas, a padronização das pastas e dos atalhos, o tema visual com fontes embutidas e, por último, o visualizador de terreno em 3D e o guia de uso.

## Desenvolvimento

```bash
cargo run -- scan --help
cargo run -- gui
```

## Licença e créditos

Código sob a licença Apache-2.0 (veja `LICENSE`). As fontes embutidas Inter e JetBrains Mono seguem a SIL Open Font License, com os textos em `assets/fonts/`.
