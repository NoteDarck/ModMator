# ModMator

CLI offline em Rust para preparar blocos de mods Minecraft em projetos JSON do Mine-imator e forks compatíveis. O programa não recompila nem modifica o Mine-imator: lê assets dos JARs, mantém um cache local e injeta um nó `modmator` no projeto base.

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

O pacote `.tar.gz` do Linux traz um script de instalação que usa os mesmos caminhos do `.deb`/`.rpm`:

```bash
tar -xzf modmator-v0.3.0-linux-x86_64.tar.gz
cd modmator
./install.sh            # instala só para o usuário em ~/.local (bin, atalho, ícone e docs)
./install.sh --system   # instala para todos em /usr/local (pede sudo se necessário)
./install.sh --uninstall  # remove os arquivos instalados
```

## Uso

> Guia passo a passo, do Minecraft ao Mine-imator (decorar, converter, visualizar e importar): [GUIA.md](GUIA.md).


### Interface gráfica

Para abrir a interface desktop no CachyOS/Linux, execute `./modmator` sem argumentos (ou `./modmator gui`). No Windows, o aplicativo abre sem janela de terminal (o console só aparece quando chamado pelo terminal com `scan` ou `--help`). A janela abre maximizada e **F11** alterna tela cheia. O `.AppImage` também abre a janela direto ao ser executado:

```bash
chmod +x modmator-v0.3.0-linux-x86_64.AppImage
./modmator-v0.3.0-linux-x86_64.AppImage
```

A janela tem duas abas. Em **Importar** você escolhe a pasta do mundo, a pasta `mods/`, o projeto base, o arquivo de saída, a configuração e os limites mínimo/máximo; o botão **Executar importação** roda o processamento em segundo plano e exibe o log, os erros e uma barra de progresso. Em **Visualizador** (simulador de terreno) o recorte é desenhado em 3D com as cores médias das texturas dos blocos achadas nos `.jar`: arraste para girar e use a roda do mouse para aproximar; blocos sem textura aparecem com cor gerada e são contados.

### Linha de comando

```bash
cargo run -- scan \
  --world ./meu_mundo \
  --mods ./mods \
  --min=-20,60,-20 \
  --max=20,80,20 \
  --base-project ./cena_base.miproject \
  --output ./cena_mobiliada.miproject
```

O programa aceita saves reais do Minecraft Java: selecione a pasta do mundo que contém `region/*.mca` em `--world`. O leitor processa regiões Anvil, chunks comprimidos e paletas de blocos NBT modernas e legadas, filtrando os blocos pelos limites informados. Para testes simples, também aceita `blocks.json` (lista de objetos `{id,state,x,y,z}`) ou `blocks.csv` (`id,x,y,z`) dentro de `--world`. Blocos sem blockstate encontrado recebem `modmator:missing_proxy` e são listados em `missing_models.json` sem interromper a execução. Antes de gravar a saída, o projeto base é copiado para `.modmator_backups/` ao lado do arquivo de saída; blocos com `facing` horizontal (`north`, `east`, `south`, `west`) entram no projeto com a rotação Y correspondente.

### CachyOS/Linux: nada aparece ao executar

O AppImage precisa ter permissão de execução (`chmod +x modmator-*-linux-x86_64.AppImage`) e, em sistemas sem FUSE, pode ser extraído e executado com `./modmator-*-linux-x86_64.AppImage --appimage-extract-and-run`. Como o AppImage não depende do FUSE para abrir a janela uma vez extraído, prefira também o `.tar.gz` ou o `.deb` se o AppImage não iniciar. Rode pelo terminal para ver os diagnósticos:

```bash
./modmator gui
./modmator scan --world ./teste/world --mods ./teste/mods \
  --min=-20,60,-20 --max=20,80,20 \
  --base-project ./teste/cena_base.miproject \
  --output ./teste/cena_mobiliada.miproject
```

O save real do Minecraft contém `region/*.mca`; informe a pasta raiz do save, e não um arquivo `.mca` isolado. Se aparecer `permission denied`, rode `chmod +x modmator`; se aparecer `projeto base não existe`, corrija o caminho de `--base-project`.

Consulte `modmator.toml.example` para classificar prefixos interativos.

## Desenvolvimento

```bash
cargo test
cargo run -- scan --help
```

A interface usa as fontes Inter e JetBrains Mono embutidas no binário (licenças SIL OFL em `assets/fonts/`). Os atalhos e o ícone ficam em `packaging/`: o mesmo `packaging/modmator.desktop` é usado pelo `.deb`, pelo `.rpm` e pelo `.AppImage`, e o `wix/main.wxs` monta o `.msi` com o atalho do Menu Iniciar.

A publicação é automatizada pelo workflow `.github/workflows/release.yml` sempre que uma tag no formato `vX.Y.Z` é enviada ao GitHub. O workflow usa empacotadores nativos de cada sistema, em vez de apenas renomear archives, e assume a versão de `Cargo.toml` (altere `version` no `Cargo.toml` e crie a tag `vX.Y.Z` correspondente).
