# ModMator

CLI offline em Rust para preparar blocos de mods Minecraft em projetos JSON do Mine-imator e forks compatíveis. O programa não recompila nem modifica o Mine-imator: lê assets dos JARs, mantém um cache local e injeta um nó `modmator` no projeto base.

## Instalação

Os binários prontos são publicados na página de [Releases](https://github.com/NoteDarck/ModMator/releases) para Windows 64-bit, Linux 64-bit, macOS Intel e macOS Apple Silicon:

- Windows: `modmator-vX.Y.Z-windows-x86_64.zip`
- Linux: `modmator-vX.Y.Z-linux-x86_64.tar.gz`
- macOS Intel: `modmator-vX.Y.Z-macos-x86_64.tar.gz`
- macOS Apple Silicon: `modmator-vX.Y.Z-macos-aarch64.tar.gz`

No Linux e no macOS, extraia o arquivo e torne o binário executável com `chmod +x modmator`. No Windows, extraia o `.zip` e execute `modmator.exe` no PowerShell.

## Uso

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

Consulte `modmator.toml.example` para classificar prefixos interativos.

## Desenvolvimento

```bash
cargo test
cargo run -- scan --help
```

A publicação é automatizada pelo workflow `.github/workflows/release.yml` sempre que uma tag no formato `vX.Y.Z` é enviada ao GitHub.
