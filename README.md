# ModMator

CLI offline em Rust para preparar blocos de mods Minecraft em projetos JSON do Mine-imator e forks compatíveis. O programa não recompila nem modifica o Mine-imator: lê assets dos JARs, mantém um cache local e injeta um nó `modmator` no projeto base.

## Instalação

Os instaladores prontos são publicados na página de [Releases](https://github.com/NoteDarck/ModMator/releases) para Windows 64-bit, Linux 64-bit, macOS Intel e macOS Apple Silicon:

- Windows: instalador `.msi` e pacote `.zip`;
- Linux: `.deb`, `.rpm`, `.AppImage` e `.tar.gz`;
- macOS Intel: `.pkg`, `.dmg` e `.tar.gz`;
- macOS Apple Silicon: `.pkg`, `.dmg` e `.tar.gz`.

No Windows, prefira o instalador `.msi`. Em distribuições Debian/Ubuntu use o `.deb`; em Fedora/RHEL use o `.rpm`. O `.AppImage` não exige instalação. No macOS, abra o `.pkg` para instalar ou o `.dmg` para executar/distribuir.

## Uso

### Interface gráfica

Para abrir a interface desktop no CachyOS/Linux, execute `./modmator` sem argumentos (ou `./modmator gui`). O `.AppImage` também abre a janela direto ao ser executado:

```bash
chmod +x modmator-v0.2.3-linux-x86_64.AppImage
./modmator-v0.2.3-linux-x86_64.AppImage
```

A janela permite escolher a pasta do mundo, a pasta `mods/`, o projeto base, o arquivo de saída, a configuração e os limites mínimo/máximo. O botão **Executar importação** roda o processamento em segundo plano e exibe o log, os erros e uma barra de progresso na própria janela.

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

A publicação é automatizada pelo workflow `.github/workflows/release.yml` sempre que uma tag no formato `vX.Y.Z` é enviada ao GitHub. O workflow usa empacotadores nativos de cada sistema, em vez de apenas renomear archives.
