# Guia: do Minecraft ao Mine-imator com o ModMator

Este guia mostra o caminho completo: decorar no Minecraft, converter com o ModMator, conferir o terreno antes de importar e abrir o resultado no Mine-imator.

## 1. Decore e salve no mundo do Minecraft

1. Abra o Minecraft Java Edition no mundo onde você vai montar a cena.
2. Decore à vontade a parte do mundo que vai usar (construções, cenário, detalhes). Anote mais ou menos as coordenadas do trecho: no jogo, a tecla **F3** mostra o bloco onde você está (x, y, z).
3. Salve e saia do mundo (**Esc → Salvar e sair**). O Minecraft grava as regiões em `region/*.mca` dentro da pasta do save.
4. A pasta do save fica em:
   - Windows: `%APPDATA%\.minecraft\saves\<nome do mundo>`
   - Linux: `~/.minecraft/saves/<nome do mundo>`
   - macOS: `~/Library/Application Support/minecraft/saves/<nome do mundo>`

O ModMator aceita também, para testes, um arquivo `blocks.json` (`{id,state,x,y,z}`) ou `blocks.csv` (`id,x,y,z`) dentro da pasta informada em **Mundo**.

## 2. Separe os mods

1. Crie uma pasta, por exemplo `mods`.
2. Copie para ela os arquivos `.jar` dos mods que têm os blocos que você quer importar (não precisa descompactar).
3. Dica para o visualizador: copie também o `.jar` do Minecraft (o arquivo da versão, em `.minecraft/versions/<versão>/<versão>.jar`) para essa pasta — é de onde saem as texturas dos blocos vanilla. Sem ele, os blocos vanilla ainda são importados, mas aparecem com cor gerada no visualizador.

## 3. Abra o ModMator

- **Windows**: abra pelo atalho do Menu Iniciar ou pelo `modmator.exe` — a janela abre direto, sem janela preta de terminal.
- **Linux**: abra pelo menu de aplicativos (`.deb`/`.rpm`), pelo `.AppImage` ou pelo `./install.sh` do `.tar.gz`.
- **macOS**: abra o `ModMator.app`.

A janela abre maximizada. **F11** alterna para tela cheia sem bordas e volta.

Na aba **Importar**, preencha:

| Campo | O que colocar |
| --- | --- |
| Mundo | Pasta do save do Minecraft (a que tem `region/*.mca`) ou pasta com `blocks.json`/`blocks.csv` |
| Mods | Pasta com os `.jar` dos mods |
| Projeto base | Um projeto `.miproject` (ou `.json`) do Mine-imator, usado como base |
| Saída | Nome e local do `.miproject` que será gravado |
| Configuração | Opcional: arquivo `modmator.toml` (veja `modmator.toml.example`) |
| Mínimo / Máximo (x,y,z) | Cantos do trecho que será importado; só entram blocos dentro do intervalo |

## 4. Veja antes de importar (Simulador de terreno)

1. Abra a aba **Visualizador**.
2. Clique em **Carregar terreno**. Ele lê o mundo com os mesmos limites da aba Importar.
3. **Arraste** com o botão esquerdo para girar a cena e use a **roda do mouse** para aproximar ou afastar.
4. As cores dos blocos vêm da textura média de cada bloco encontrada nos `.jar`. Blocos sem textura aparecem com uma cor gerada e são contados na linha de aviso — isso é só visual e não muda o que é importado.
5. Se o recorte estiver grande demais, o aviso de faces limitadas aparece e a pré-visualização mostra só uma parte; reduza os limites na aba **Importar** e carregue de novo.

Para mudar o trecho: volte à aba **Importar**, ajuste Mínimo/Máximo e clique de novo em **Carregar terreno**.

## 5. Importe

1. Na aba **Importar**, clique em **Executar importação**.
2. A barra de progresso e o log aparecem na própria janela (o botão **Limpar log** apaga o texto do log).
3. Ao terminar:
   - o projeto novo é gravado no caminho de **Saída**;
   - o projeto base é copiado antes para a pasta `.modmator_backups/` ao lado da saída;
   - o relatório `missing_models.json` é gravado ao lado da saída: lista os blocos sem blockstate (que entram como `modmator:missing_proxy`) com contagem e coordenadas.
4. Blocos com `facing` horizontal (`north`, `east`, `south`, `west`) entram com a rotação Y correspondente. Prefixos que devem virar blocos interativos separados ficam em `interactive = [...]` no `modmator.toml`.

## 6. Abra no Mine-imator

Abra o arquivo de **Saída** (`.miproject`) no Mine-imator. O ModMator não altera o Mine-imator: ele injeta um nó `modmator` no projeto base, com as listas `static` e `interactive`, e cada item tem `id`, `position`, `rotation`, `state` e `model`.

## Linha de comando (opcional)

```bash
modmator scan \
  --world ./mundo --mods ./mods \
  --min=-20,60,-20 --max=20,80,20 \
  --base-project ./cena_base.miproject \
  --output ./cena_mobiliada.miproject
```

No Windows, quando o programa é chamado pelo terminal com `scan` (ou `--help`), ele usa o console do terminal para mostrar o texto; aberto pelo atalho ou com dois cliques, abre só a janela.

## Problemas comuns

- **"projeto base não existe"** — confira o caminho do `.miproject` no campo Projeto base.
- **"pasta/arquivo do mundo não existe"** — o campo Mundo deve ser a pasta do save (com `region/`), não um arquivo `.mca` isolado.
- **Nada aparece ao abrir o AppImage no Linux** — rode `chmod +x modmator-*-linux-x86_64.AppImage`; sem FUSE, use `./modmator-*-linux-x86_64.AppImage --appimage-extract-and-run`; ou prefira o `.tar.gz` com `./install.sh` ou o `.deb`/`.rpm`.
- **Blocos sem cor no visualizador** — faltam os `.jar` com os assets desses blocos na pasta Mods (para vanilla, o `.jar` do Minecraft).
- **A importação demora** — o tempo depende do tamanho do recorte e da quantidade de JARs; acompanhe pelo log.
