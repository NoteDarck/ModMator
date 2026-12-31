# ModMator

CLI offline em Rust para preparar blocos de mods Minecraft em projetos JSON do Mine-imator e forks compatíveis. O programa não recompila nem modifica o Mine-imator: lê assets dos JARs, mantém um cache local e injeta um nó `modmator` no projeto base.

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
