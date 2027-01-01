# Guia: exportar um recorte Minecraft para o Mine-imator

O ModMator lê um save do Minecraft Java, mostra uma prévia da área escolhida e exporta um cenário `.schematic`. A seleção pode ser ajustada no mapa superior do simulador.

## 1. Prepare o mundo e os mods

Salve e feche o mundo no Minecraft Java Edition. A pasta escolhida deve ser a pasta do save, que contém `region/`. Os caminhos usuais são:

- Windows: `%APPDATA%\.minecraft\saves\<nome do mundo>`
- Linux: `~/.minecraft/saves/<nome do mundo>`
- macOS: `~/Library/Application Support/minecraft/saves/<nome do mundo>`

Coloque os arquivos `.jar` dos mods em uma pasta. Para colorir blocos vanilla na prévia, inclua também o JAR da versão do Minecraft, geralmente em `.minecraft/versions/<versão>/<versão>.jar`. O ModMator não precisa dos JARs para ler os blocos do save; eles são usados para buscar texturas e gerar os assets auxiliares de blocos modded.

Para testes, em vez de um save, use um arquivo `blocks.json` com objetos `{id,state,x,y,z}`, um `blocks.csv` com colunas `id,x,y,z`, ou uma pasta contendo um desses arquivos.

## 2. Abra o ModMator e escolha a área

Abra o aplicativo pelo atalho ou executável. Na aba **Importar**, clique em **Detectar Minecraft automaticamente** para procurar saves e mods nas pastas padrão. Se preferir, selecione manualmente a pasta do save e a pasta dos JARs. Escolha também o caminho de saída terminado em `.schematic`; os últimos caminhos usados ficam salvos para a próxima execução.

Informe as coordenadas mínimas e máximas como `x,y,z`. Os limites incluem os blocos nas próprias coordenadas. Você pode inverter a ordem dos cantos. Os botões de tamanho rápido definem recortes de **50×20×50**, **200×30×200** ou **400×50×400** blocos. Em um save real, **Spawn do mundo** e **Posição do jogador** criam automaticamente um recorte de 64×32×64 ao redor do ponto escolhido.

Abra a aba **Visualizador** e clique em **Carregar terreno**. O mapa superior mostra a área horizontal do recorte. Arraste de um canto ao outro para reduzir a seleção; a altura Y fica igual. A prévia será atualizada com o novo recorte. Na visualização 3D, arraste para girar e use a roda do mouse para aproximar ou afastar.

Em saves reais, o visualizador também lê o `level.dat` da pasta escolhida e mostra a dimensão, a versão do mundo, o tempo, o spawn e a posição do jogador. Os marcadores **Spawn** e **Jogador** aparecem na cena 3D quando essas posições ficam dentro do recorte visível.

Se blocos aparecerem com cores geradas, o visualizador não encontrou uma textura correspondente nos JARs fornecidos. Isso afeta a cor da prévia, não a leitura do bloco do mundo.

## 3. Exporte e abra no Mine-imator

Volte à aba **Importar** e clique em **Executar importação**. A barra de progresso e o log mostram o andamento. Ao terminar, importe o arquivo `.schematic` no Mine-imator como **Scenery**.

A saída usa gzip-NBT no formato Sponge Schematic v1, com dimensões, paleta e dados dos blocos. O Mine-imator só exibe os IDs de bloco que sua instalação reconhece. Para blocos de mods, o ModMator tenta gerar arquivos `.mimodel` e texturas PNG na pasta `<nome>_mod_models`, ao lado do cenário. Um manifesto `<nome>_mod_models.json` lista os assets exportados e os blocos sem modelo/textura encontrados.

Os `.mimodel` são assets separados. O formato `.schematic` não os associa automaticamente aos IDs de blocos modded. Importe esses modelos individualmente no Mine-imator ou instale os assets correspondentes de modo que o Mine-imator reconheça esses blocos.

## Linha de comando

O comando `scan` executa uma exportação sem abrir a interface:

```bash
modmator scan \
  --world ./mundo \
  --mods ./mods \
  --min=-20,60,-20 \
  --max=20,80,20 \
  --output ./cena.schematic
```

`--world` aceita a pasta do save, um arquivo `blocks.json` ou `blocks.csv`, ou uma pasta que contenha um desses arquivos. Use `modmator --help` para ver os comandos disponíveis.

## Problemas comuns

- **O mundo não é encontrado:** selecione a pasta do save com `region/`, não um arquivo `.mca` isolado.
- **O recorte não contém blocos:** confira os limites x,y,z e se eles cobrem as coordenadas da construção.
- **Blocos modded não aparecem no Mine-imator:** o cenário preserva os IDs e estados, mas o Mine-imator precisa conhecer os assets desses blocos. Os `.mimodel` exportados são arquivos separados e não são associados automaticamente pelo `.schematic`.
- **A prévia mostra cores geradas:** adicione à pasta Mods os JARs que contêm as texturas. Para blocos vanilla, inclua o JAR da versão do Minecraft.
- **O AppImage não abre no Linux:** torne-o executável com `chmod +x modmator-*.AppImage`. Se o sistema não tiver FUSE, use `--appimage-extract-and-run` ou instale o pacote `.deb`, `.rpm` ou `.tar.gz`.
