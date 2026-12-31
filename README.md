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

Para abrir a interface desktop no CachyOS/Linux, execute:

```bash
./modmator gui
```

A janela permite escolher a pasta do mundo, a pasta `mods/`, o projeto base, o arquivo de saída, a configuração e os limites mínimo/máximo. O botão **Executar importação** roda o processamento em segundo plano e exibe o log e os erros na própria janela.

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

A primeira versão aceita `blocks.json` (lista de objetos `{id,state,x,y,z}`) ou `blocks.csv` (`id,x,y,z`) dentro de `--world`. Isso permite validar o pipeline sem depender de uma versão específica do formato Anvil; o adaptador `.mca`/`.litematic` fica isolado na camada de entrada. Blocos sem blockstate encontrado recebem `modmator:missing_proxy` e são listados em `missing_models.json` sem interromper a execução.

### CachyOS/Linux: nada aparece ao executar

Não abra o binário pelo gerenciador de arquivos, pois a janela de terminal pode fechar imediatamente. Execute pelo terminal para ver os diagnósticos:

```bash
./modmator --help
./modmator scan --world ./teste/world --mods ./teste/mods \
  --min=-20,60,-20 --max=20,80,20 \
  --base-project ./teste/cena_base.miproject \
  --output ./teste/cena_mobiliada.miproject
```

O save real do Minecraft contém `region/*.mca`. A versão atual informa claramente que esse formato ainda não está habilitado; para testar o pipeline disponível, crie `blocks.json` dentro de `--world` ou use `blocks.csv`. Se aparecer `permission denied`, rode `chmod +x modmator`; se aparecer `projeto base não existe`, corrija o caminho de `--base-project`.

Consulte `modmator.toml.example` para classificar prefixos interativos.

## Desenvolvimento

```bash
cargo test
cargo run -- scan --help
```

A publicação é automatizada pelo workflow `.github/workflows/release.yml` sempre que uma tag no formato `vX.Y.Z` é enviada ao GitHub. O workflow usa empacotadores nativos de cada sistema, em vez de apenas renomear archives.
