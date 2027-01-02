# ModMator — Checklist do importador de mundos Minecraft

> Documento de continuidade para agentes que trabalharem neste projeto. Atualize as caixas de seleção e a seção de estado atual após cada mudança relevante.

## Objetivo principal do projeto

O ModMator existe principalmente para resolver uma limitação do Mine-imator: o Mine-imator não importa diretamente os modelos e as texturas dos mods do Minecraft Java. O produto final deve transformar um recorte de um mundo Minecraft em um cenário utilizável no Mine-imator, levando junto os modelos, as geometrias, os estados e as texturas dos blocos modded usados naquele recorte.

O projeto não deve ser tratado apenas como um visualizador de mundo ou conversor de `.mca`. A leitura de `level.dat` e dos chunks é o meio para descobrir quais blocos aparecem no cenário; a entrega principal é um pacote de cenário e assets modded que o usuário consiga abrir e utilizar no Mine-imator.

Fluxo obrigatório do produto:

1. Selecionar a pasta do mundo ou diretamente o arquivo `level.dat`.
2. Ler os metadados do mundo a partir de `level.dat`.
3. Localizar e ler os chunks reais em `region/r.x.z.mca`.
4. Visualizar o recorte em 3D com a geometria e as texturas reais do Minecraft.
5. Resolver modelos, blockstates e texturas vanilla e de mods.
6. Identificar quais blocos vanilla e modded realmente aparecem no recorte.
7. Resolver os modelos e texturas reais usados por esses blocos nos JARs dos mods e resource packs.
8. Exportar um cenário compatível com o Mine-imator e um pacote de assets modded prontos para uso.

## Regras importantes

- O arquivo correto é `level.dat`; `leveldata.dat` não é o nome padrão do Minecraft.
- `level.dat` contém metadados, mas não contém todos os blocos do terreno.
- Os blocos do mundo ficam nos arquivos `region/r.x.z.mca`.
- Para importar um mundo completo, nunca descartar a pasta pai de `level.dat`.
- Um `.schematic` sozinho não registra automaticamente modelos customizados de mods no Mine-imator.
- Modelos e texturas modded são o objetivo central do ModMator, não uma funcionalidade opcional.
- Todo bloco modded usado no recorte deve ter um status: exportado, substituído por fallback ou não resolvido.
- O pacote final deve conter os assets modded usados e instruções claras para disponibilizá-los no Mine-imator.
- Não substituir a renderização real por apenas cores médias das texturas na versão final.
- Não quebrar o suporte atual a mundos Anvil, `blocks.json`, `blocks.csv`, CLI e GUI.

## Estado atual conhecido

### Já implementado

- [x] Leitura de regiões Anvil `.mca` com `fastanvil`.
- [x] Leitura de paletas NBT modernas e legadas.
- [x] Filtro de blocos por coordenadas mínimas e máximas.
- [x] Leitura de `level.dat` gzip-NBT.
- [x] Extração de DataVersion, dimensão, tempo, spawn e posição do jogador.
- [x] Aceitação de pasta do mundo na GUI.
- [x] Aceitação direta de `level.dat` pelo backend e pelo seletor da GUI.
- [x] Mensagem específica para o nome incorreto `leveldata.dat`.
- [x] Visualizador 3D básico com rotação e zoom.
- [x] Mapa superior com seleção por arrasto.
- [x] Marcadores de spawn e jogador.
- [x] Busca de blockstates/modelos/texturas em JARs.
- [x] Exportação inicial de PNGs e modelos `.mimodel` para blocos modded.
- [x] Manifesto de assets exportados e blocos não resolvidos.
- [x] Exportação `.schematic` para abrir como Scenery no Mine-imator.
- [x] Barra de progresso na GUI.
- [x] Detecção automática inicial de saves e pastas de mods.
- [x] Persistência básica da última sessão.
- [x] Presets de recorte e centralização no spawn/jogador.
- [x] Testes unitários para Anvil, NBT, paletas e schematic.

### Limitações atuais

- [ ] O preview ainda usa cor média em várias situações, e não textura real por face.
- [ ] A geometria do preview ainda é predominantemente um cubo por bloco.
- [ ] Variants, multipart, rotação e herança de modelos ainda não estão completos.
- [ ] O exportador `.mimodel` ainda não reproduz integralmente todos os elementos do modelo Minecraft.
- [x] O exportador já converte múltiplos `elements` resolvidos do modelo Minecraft em múltiplas formas no `.mimodel`.
- [x] O resolvedor já percorre `parent` para obter `elements` herdados quando o modelo filho não os define.
- [x] O exportador coleta e grava todas as texturas declaradas pelos modelos resolvidos, mantendo a primeira no nome compatível legado.
- [x] O exportador preserva UV completo e referência de textura para cada face do `element`.
- [ ] O renderer/exportador ainda precisa converter essas referências em um atlas e associá-las ao nome final de cada PNG.
- [ ] A associação automática de assets modded no Mine-imator ainda não está resolvida.
- [ ] Entidades e block entities ainda não são visualizadas/exportadas integralmente.
- [ ] Resource packs ainda não são tratados como fonte prioritária de assets.

## Critério de aceite do objetivo principal

O objetivo principal só deve ser marcado como concluído quando um mundo de teste contiver blocos de pelo menos dois mods diferentes e o ModMator conseguir:

- [ ] Ler o mundo a partir da pasta ou de `level.dat`.
- [ ] Localizar os blocos modded nos chunks selecionados.
- [ ] Identificar o JAR responsável por cada namespace.
- [ ] Resolver blockstate, modelo, parent, elementos, UV e texturas reais.
- [ ] Mostrar esses blocos com sua aparência real no visualizador 3D.
- [ ] Exportar os modelos e todas as texturas necessárias para um pacote separado.
- [ ] Associar cada bloco do recorte ao asset exportado por meio de um manifesto.
- [ ] Abrir o cenário no Mine-imator sem substituir blocos modded por cubos genéricos silenciosamente.
- [ ] Informar claramente qualquer bloco que não possa ser convertido.

Uma cor média, um cubo genérico ou apenas o ID do bloco não contam como importação de modelo modded concluída. Esses recursos só podem existir como fallback visual ou modo de diagnóstico.

---

# Fase 0 — Preparação e contratos internos

- [ ] Confirmar o formato de entrada aceito:
  - [ ] pasta do mundo;
  - [ ] arquivo direto `level.dat`;
  - [ ] `blocks.json` para testes;
  - [ ] `blocks.csv` para testes.
- [ ] Criar tipos internos estáveis:
  - [ ] `World`;
  - [ ] `WorldMetadata`;
  - [ ] `Dimension`;
  - [ ] `Chunk`;
  - [ ] `BlockStateInstance`;
  - [ ] `BlockModel`;
  - [ ] `ResolvedAsset`;
  - [ ] `TextureAtlas`.
- [ ] Separar claramente as camadas:
  - [ ] carregamento do mundo;
  - [ ] resolução de assets;
  - [ ] renderização;
  - [ ] seleção;
  - [ ] exportação.
- [ ] Manter APIs testáveis sem depender da GUI.
- [ ] Documentar erros de entrada sem mensagens genéricas.

# Fase 1 — Carregamento real do mundo

## `level.dat`

- [x] Descompactar gzip.
- [x] Ler o compound NBT raiz.
- [x] Ler `DataVersion`.
- [x] Ler `SpawnX`, `SpawnY`, `SpawnZ`.
- [x] Ler posição do jogador.
- [x] Ler dimensão.
- [x] Ler tempo do mundo.
- [ ] Ler seed quando disponível.
- [ ] Ler regras de jogo importantes.
- [ ] Detectar corretamente mundos com jogador ausente.
- [ ] Detectar dimensões adicionais (`DIM-1`, `DIM1`).
- [ ] Mostrar a dimensão escolhida na GUI.

## Regiões Anvil

- [x] Descobrir `region/*.mca`.
- [x] Ler chunks comprimidos suportados pelo `fastanvil`.
- [x] Ler chunks vazios sem falhar o mundo inteiro.
- [x] Ler coordenadas de chunk.
- [x] Ler paleta moderna `sections/block_states`.
- [x] Ler estruturas legadas `Sections/Palette/BlockStates`.
- [x] Respeitar seções negativas.
- [ ] Tratar chunk corrompido com aviso e continuar quando possível.
- [ ] Carregar apenas chunks que intersectam o recorte solicitado.
- [ ] Evitar manter todos os blocos do mundo na memória.
- [ ] Adicionar cache de chunks lidos.
- [ ] Adicionar testes com arquivo `.mca` real mínimo.

## Blocos especiais

- [ ] Ler propriedades completas dos blocos.
- [ ] Ler block entities.
- [ ] Ler inventários de baús e máquinas quando aplicável.
- [ ] Ler sinais, letreiros e textos.
- [ ] Ler portas, camas e blocos multi-parte.
- [ ] Definir política para líquidos, fogo, plantas e blocos invisíveis.

# Fase 2 — Descoberta e resolução de assets

## Descoberta

- [x] Procurar JARs em uma pasta de mods.
- [x] Procurar a instalação vanilla quando possível.
- [x] Procurar caminhos comuns do Minecraft.
- [ ] Detectar automaticamente a versão vanilla compatível com `DataVersion`.
- [ ] Detectar instâncias do Prism Launcher por instância, não apenas pela pasta raiz.
- [ ] Detectar instâncias do Modrinth App.
- [ ] Detectar CurseForge/Overwolf quando possível.
- [ ] Permitir adicionar JARs manualmente.
- [ ] Permitir adicionar resource packs.
- [ ] Mostrar origem, nome e versão de cada JAR.
- [ ] Mostrar conflitos de namespace e prioridade de assets.

## Blockstates

- [x] Ler `assets/<namespace>/blockstates/<name>.json`.
- [x] Resolver `variants` de acordo com o estado do bloco.
- [x] Resolver `multipart`.
- [ ] Resolver listas de modelos aleatórios de forma determinística.
- [x] Aplicar `x` e `y` dos modelos selecionados pelo blockstate.
- [ ] Aplicar `uvlock`.
- [ ] Informar blockstates ausentes.
- [x] Criar testes para variantes e multipart.

## Modelos

- [x] Ler `assets/<namespace>/models/block/*.json`.
- [x] Resolver `parent` recursivamente.
- [x] Resolver `textures` herdadas.
- [x] Resolver referências `#texture`.
- [x] Converter `elements` em faces 3D.
- [x] Ler `from`, `to`, `rotation`, `origin` e `rescale` dos elementos; a exportação cuboide usa o bounding box transformado.
- [ ] Preservar a orientação exata da rotação interna em uma malha não axis-aligned.
- [x] Tratar modelos sem `elements` que dependem do parent.
- [ ] Tratar modelos builtin com fallback explícito.
- [ ] Criar relatório por modelo não resolvido.

## Texturas

- [ ] Ler PNGs de vanilla, mods e resource packs.
- [ ] Respeitar a prioridade de resource pack.
- [ ] Manter alpha/transparência.
- [ ] Detectar texturas emissivas quando o formato permitir.
- [ ] Fallback visual magenta/preto para textura ausente.
- [ ] Criar atlas de texturas com UVs.
- [ ] Usar filtro nearest para preservar pixel art.
- [ ] Criar cache de texturas por hash/origem.

# Fase 3 — Renderer 3D real

- [ ] Substituir cor média como caminho principal.
- [x] Gerar faces reais a partir dos `elements` resolvidos, mantendo fallback cúbico quando necessário.
- [x] Carregar UV completo e referência de textura por face na malha do preview.
- [x] Transportar PNGs resolvidos ao `Terrain` e criar `TextureHandle` com filtro nearest na GUI.
- [x] Resolver referências encadeadas `#texture` para o caminho canônico do PNG.
- [ ] Aplicar todas as texturas e UVs reais dessas faces no renderer `egui`; ainda falta cobrir todas as variantes/multipart e materiais por face sem fallback.
- [ ] Usar atlas texturizado na GPU ou backend apropriado.
- [ ] Renderizar transparência/cutout com ordem adequada.
- [ ] Aplicar iluminação básica por face.
- [ ] Aplicar ambient occlusion opcional.
- [x] Mostrar bounds de modelos não cúbicos no preview; a textura real ainda está pendente.
- [ ] Mostrar escadas, slabs, portas, trilhos e plantas.
- [ ] Mostrar rotação de blocos conforme o estado.
- [ ] Mostrar blocos sem asset com material de erro identificável.
- [ ] Permitir alternar entre:
  - [ ] textura real;
  - [ ] modo estrutura;
  - [ ] modo wireframe;
  - [ ] modo blocos ausentes.
- [ ] Adicionar câmera superior, frontal e lateral.
- [ ] Adicionar centralizar no spawn.
- [ ] Adicionar centralizar no jogador.
- [ ] Adicionar grade e eixos de coordenadas.
- [ ] Adicionar legenda de marcadores.
- [ ] Manter limite de faces e oferecer aviso para recortes grandes.
- [ ] Implementar carregamento assíncrono sem travar a GUI.
- [ ] Adicionar barra de progresso para leitura, assets e malha.

# Fase 4 — Seleção e experiência de uso

- [x] Selecionar pasta do mundo.
- [x] Selecionar diretamente `level.dat`.
- [x] Detecção automática inicial.
- [x] Lembrar última sessão.
- [x] Presets de tamanho.
- [x] Centralizar no spawn/jogador.
- [x] Seleção por arrasto no mapa superior.
- [ ] Selecionar bloco individual por clique na cena 3D.
- [ ] Definir primeiro e segundo canto por clique 3D.
- [ ] Exibir caixa 3D semitransparente do recorte.
- [ ] Exibir dimensões e volume em tempo real.
- [ ] Filtrar por namespace/mod.
- [ ] Filtrar por ID de bloco.
- [ ] Ocultar blocos transparentes.
- [ ] Ocultar blocos de fundo.
- [ ] Criar fluxo guiado em etapas:
  - [ ] Mundo;
  - [ ] Assets;
  - [ ] Área;
  - [ ] Visualização;
  - [ ] Exportação.
- [ ] Adicionar confirmação antes de exportar recortes muito grandes.
- [ ] Adicionar diagnóstico com solução sugerida.

# Fase 5 — Exportação para Mine-imator

Esta fase é a entrega principal do projeto. O arquivo `.schematic` representa a posição e os IDs dos blocos, mas o pacote modded é o que permite levar ao Mine-imator os modelos e texturas que ele não conhece sozinho.

## Schematic

- [x] Exportar gzip-NBT Sponge Schematic v1.
- [x] Preservar IDs e estados básicos.
- [ ] Validar compatibilidade com versões reais do Mine-imator.
- [ ] Definir origem e eixos de forma documentada.
- [ ] Preservar block entities quando suportado.
- [ ] Gerar relatório final com contagens.

## Assets modded

- [x] Exportar PNG representativo inicial.
- [x] Exportar `.mimodel` cúbico inicial.
- [x] Gerar manifesto.
- [ ] Exportar geometria real derivada dos `elements` do modelo Minecraft.
- [ ] Exportar todos os PNGs usados por um modelo.
- [ ] Preservar UV e rotação.
- [ ] Preservar transparência.
- [ ] Gerar nomes de arquivos estáveis e sem colisão.
- [ ] Registrar JAR de origem e versão.
- [ ] Registrar estados usados no recorte.
- [ ] Criar pacote de assets pronto para importar no Mine-imator.
- [ ] Fazer o pacote conter somente os modelos e texturas usados no recorte, salvo quando o usuário escolher "exportar catálogo completo".
- [ ] Criar uma tabela de correspondência `namespace:id + blockstate -> asset Mine-imator`.
- [ ] Garantir que nenhum bloco modded seja silenciosamente convertido em bloco vanilla.
- [ ] Mostrar no final quantos modelos modded foram realmente exportados.
- [ ] Mostrar no final quantos modelos ficaram pendentes e por quê.
- [ ] Investigar se é possível gerar um projeto/cena Mine-imator que referencie automaticamente os modelos.
- [ ] Documentar claramente o que o formato `.schematic` não consegue registrar.

# Fase 6 — Testes obrigatórios

- [ ] Teste `level.dat` vanilla real.
- [ ] Teste mundo com `level.dat` selecionado diretamente.
- [ ] Teste mundo com nome incorreto `leveldata.dat` e mensagem clara.
- [ ] Teste mundo sem `region/`.
- [ ] Teste mundo com regiões negativas.
- [ ] Teste mundo com chunk vazio.
- [ ] Teste mundo com chunk corrompido.
- [ ] Teste Minecraft 1.16.
- [ ] Teste Minecraft 1.18+.
- [ ] Teste mundo com blocos modded.
- [ ] Teste mod com modelo pai.
- [ ] Teste mod com multipart.
- [ ] Teste textura transparente.
- [ ] Teste textura ausente.
- [ ] Teste seleção invertida.
- [ ] Teste recorte grande e limite de memória.
- [ ] Teste exportação aberta pelo Mine-imator.
- [ ] Teste Windows.
- [ ] Teste Linux/CachyOS.
- [ ] Teste macOS Intel.
- [ ] Teste macOS Apple Silicon.

Antes de cada release, executar:

```bash
cargo fmt --all
cargo test
cargo check
git diff --check
```

# Fase 7 — Releases

- [ ] Atualizar versão em `Cargo.toml`.
- [ ] Confirmar `Cargo.lock` atualizado.
- [ ] Revisar `.github/workflows/release.yml`.
- [ ] Confirmar builds Windows, Linux e macOS.
- [ ] Confirmar que os assets necessários estão empacotados.
- [ ] Criar tag sem sobrescrever tags existentes.
- [ ] Aguardar todos os jobs do GitHub Actions.
- [ ] Confirmar publicação dos instaladores.
- [ ] Testar pelo menos um instalador de cada família de sistema.
- [ ] Atualizar README/GUIA com a versão e limitações conhecidas.

# Estado de execução

- Versão do código na criação deste checklist: `v0.4.3`.
- Último commit conhecido: `387a6e1`.
- Próximo grande objetivo: substituir o preview por renderização de modelos Minecraft reais com atlas de texturas.
- Ao trabalhar neste documento, marcar tarefas concluídas com `[x]`, registrar limitações novas e não remover histórico sem explicar no commit.


# Backlog adicional de ideias

Esta seção reúne ideias que não são necessárias para o primeiro renderer real, mas podem transformar o ModMator em uma ferramenta completa de preparação de cenas Minecraft. Cada item deve ser avaliado por impacto, complexidade e compatibilidade com o Mine-imator antes de ser implementado.

## Prioridade alta — tornar o fluxo mais confiável

- [ ] Criar um assistente de primeiro uso com cinco etapas: mundo, assets, área, visualização e exportação.
- [ ] Exibir uma tela de diagnóstico antes da leitura, com `level.dat`, regiões encontradas, versão detectada e JARs disponíveis.
- [ ] Permitir cancelar leitura, resolução de assets e exportação sem deixar arquivos incompletos.
- [ ] Usar diretório temporário para exportar e mover os arquivos para o destino apenas quando tudo terminar.
- [ ] Fazer backup automático de uma exportação anterior antes de substituí-la.
- [ ] Adicionar botão para abrir a pasta de saída no gerenciador de arquivos.
- [ ] Adicionar botão para abrir o README/guia local.
- [ ] Salvar e restaurar a última aba aberta, câmera, zoom e seleção.
- [ ] Detectar quando o mundo ainda está aberto no Minecraft e mostrar aviso de possível leitura inconsistente.
- [ ] Validar permissões de leitura e escrita antes de iniciar uma operação longa.
- [ ] Gerar um relatório final em HTML ou JSON com todos os avisos e assets ausentes.

## Compatibilidade com versões do Minecraft

- [ ] Criar uma tabela interna de `DataVersion` para versões conhecidas.
- [ ] Detectar automaticamente a versão aproximada do JAR vanilla correspondente ao mundo.
- [ ] Avisar quando a versão do mundo e a versão dos JARs forem incompatíveis.
- [ ] Suportar mudanças de paleta entre versões antigas, 1.16+, 1.18+ e versões futuras.
- [ ] Criar testes de regressão com saves de várias versões.
- [ ] Tratar corretamente o Overworld, Nether e End.
- [ ] Permitir escolher uma dimensão em uma lista em vez de exigir caminhos manuais.
- [ ] Detectar submundos de servidores e estruturas de dimensões customizadas.
- [ ] Permitir selecionar múltiplos mundos e criar uma fila de exportação.

## Resource packs e assets

- [ ] Permitir adicionar um ou mais resource packs `.zip`.
- [ ] Respeitar a ordem de prioridade dos resource packs.
- [ ] Mostrar qual arquivo forneceu cada textura e modelo.
- [ ] Detectar texturas com animação e escolher um frame representativo.
- [ ] Suportar texturas emissivas quando existirem.
- [ ] Suportar modelos de itens usados como parte de blocos.
- [ ] Detectar modelos gerados por loaders específicos quando possível.
- [ ] Criar cache de assets com hash do JAR/resource pack e da versão do Minecraft.
- [ ] Invalidar o cache automaticamente quando um JAR mudar.
- [ ] Permitir limpar o cache pela interface.
- [ ] Mostrar um navegador de assets com pesquisa por namespace e nome.
- [ ] Permitir visualizar uma textura individual antes da exportação.
- [ ] Permitir substituir manualmente uma textura ausente.

## Renderer e qualidade visual

- [ ] Implementar occlusion culling por chunk.
- [ ] Implementar frustum culling para não desenhar o que está fora da câmera.
- [ ] Implementar level of detail para cenas muito grandes.
- [ ] Criar carregamento progressivo: primeiro terreno, depois modelos e texturas.
- [ ] Mostrar uma miniatura ou visão geral enquanto a cena completa carrega.
- [ ] Implementar céu, neblina e cor de ambiente configuráveis.
- [ ] Implementar iluminação direcional básica.
- [ ] Adicionar ambient occlusion opcional.
- [ ] Adicionar seleção de modo de renderização: sólido, texturizado e wireframe.
- [ ] Adicionar modo de visualização de chunks e regiões.
- [ ] Mostrar bordas de chunk e coordenadas de região.
- [ ] Mostrar eixos X, Y e Z.
- [ ] Adicionar régua de distância.
- [ ] Permitir capturar screenshots da visualização.
- [ ] Permitir exportar uma imagem da câmera atual.
- [ ] Permitir salvar e recuperar posições de câmera.
- [ ] Adicionar controles de teclado semelhantes a editores 3D.
- [ ] Suportar seleção por caixa, laço e pincel.
- [ ] Permitir ocultar uma camada Y específica.
- [ ] Permitir ocultar blocos por namespace ou categoria.

## Entidades e conteúdo especial

- [ ] Ler entidades móveis do mundo.
- [ ] Mostrar entidades como marcadores ou modelos simples.
- [ ] Ler posições e rotações de entidades.
- [ ] Permitir ocultar mobs, itens, partículas e projéteis.
- [ ] Ler armor stands e poses quando disponíveis.
- [ ] Ler aldeões e profissões como metadados.
- [ ] Ler textos de placas e letreiros.
- [ ] Ler cabeçalhos de mapas e pinturas.
- [ ] Ler conteúdos de baús e contêineres.
- [ ] Mostrar ou ocultar block entities em um filtro próprio.
- [ ] Exportar uma lista de entidades selecionadas.
- [ ] Definir política explícita para redstone, líquidos e blocos animados.

## Exportação para Mine-imator

- [ ] Criar um pacote único contendo schematic, modelos, texturas e manifesto.
- [ ] Criar nomes de arquivos previsíveis, estáveis e sem colisões entre mods.
- [ ] Preservar namespace e ID original em metadados do modelo.
- [ ] Gerar um arquivo de instruções de importação junto ao pacote.
- [ ] Criar uma prévia dos assets modded exportados.
- [ ] Exportar somente os modelos efetivamente usados no recorte.
- [ ] Oferecer opção de exportar todos os assets detectados.
- [ ] Oferecer opção de consolidar texturas em um atlas para o Mine-imator.
- [ ] Investigar geração automática de bibliotecas de modelos do Mine-imator.
- [ ] Investigar se é possível gerar uma cena Mine-imator já com referências aos modelos.
- [ ] Criar adaptadores para formatos de cenário alternativos se necessário.
- [ ] Testar abertura real dos arquivos em versões diferentes do Mine-imator.
- [ ] Documentar limitações que não podem ser resolvidas pelo formato `.schematic`.

## Performance e estabilidade

- [ ] Medir tempo de leitura por região, chunk e quantidade de blocos.
- [ ] Adicionar métricas opcionais no relatório de diagnóstico.
- [ ] Processar regiões em paralelo com limite configurável de threads.
- [ ] Evitar abrir o mesmo JAR repetidamente durante a resolução.
- [ ] Indexar entradas dos JARs uma única vez.
- [ ] Fazer cache de blockstates, modelos e texturas resolvidos.
- [ ] Limitar memória usada pelo atlas e pela malha.
- [ ] Adicionar modo de baixo consumo para computadores fracos.
- [ ] Mostrar estimativa de tempo restante em operações longas.
- [ ] Fazer recuperação parcial quando uma região estiver corrompida.
- [ ] Garantir que o cancelamento encerre threads e feche arquivos.
- [ ] Criar testes de stress com recortes grandes.
- [ ] Criar benchmark de leitura, resolução e renderização.

## Segurança e confiabilidade

- [ ] Tratar JARs e resource packs como arquivos não confiáveis.
- [ ] Impedir travessia de diretórios ao extrair nomes de assets.
- [ ] Limitar tamanho de entradas compactadas antes de descompactar.
- [ ] Limitar profundidade de herança de modelos.
- [ ] Detectar ciclos de `parent` e referências de textura.
- [ ] Validar JSON e NBT antes de consumir grandes quantidades de memória.
- [ ] Nunca executar conteúdo encontrado dentro de JARs.
- [ ] Sanitizar nomes de arquivos exportados.
- [ ] Informar claramente quais arquivos serão criados antes da exportação.
- [ ] Evitar sobrescrever arquivos sem confirmação explícita.

## Interface e acessibilidade

- [ ] Adicionar modo claro e modo escuro.
- [ ] Permitir aumentar tamanho das fontes.
- [ ] Melhorar contraste de avisos e textos secundários.
- [ ] Adicionar atalhos de teclado documentados.
- [ ] Adicionar tooltips em todos os controles técnicos.
- [ ] Oferecer linguagem simples para usuários iniciantes.
- [ ] Manter modo avançado para usuários experientes.
- [ ] Adicionar navegação por teclado.
- [ ] Informar o motivo de cada erro e a ação recomendada.
- [ ] Permitir copiar logs e diagnósticos com um botão.
- [ ] Adicionar botão para gerar um pacote de diagnóstico para suporte.
- [ ] Adicionar suporte a português, inglês e espanhol.

## Integração com ferramentas externas

- [ ] Detectar Prism Launcher, Modrinth App, CurseForge e MultiMC.
- [ ] Permitir selecionar uma instância específica.
- [ ] Detectar automaticamente a pasta de saída do Mine-imator.
- [ ] Adicionar opção para abrir o Mine-imator após a exportação.
- [ ] Adicionar integração opcional com pastas de projeto.
- [ ] Permitir arrastar e soltar `level.dat`, pastas de mundo, JARs e resource packs na janela.
- [ ] Permitir arrastar um mundo diretamente para o executável.
- [ ] Criar comandos CLI para listar mundos, assets e modelos resolvidos.
- [ ] Criar comando CLI para gerar apenas o catálogo de assets.
- [ ] Criar comando CLI para validar um mundo sem exportar.
- [ ] Criar comando CLI para exportar vários recortes em lote.

## Qualidade do projeto e colaboração

- [ ] Documentar cada módulo novo no README de arquitetura.
- [ ] Manter changelog por versão.
- [ ] Usar issues ou tarefas para cada fase grande.
- [ ] Exigir testes para mudanças no parser Anvil e no resolvedor de modelos.
- [ ] Adicionar fixtures pequenas e redistribuíveis para testes.
- [ ] Não adicionar saves reais de usuários ao repositório.
- [ ] Adicionar revisão automática de YAML do GitHub Actions.
- [ ] Testar instaladores em máquinas limpas.
- [ ] Registrar limitações conhecidas em cada release.
- [ ] Manter compatibilidade com sistemas sem GPU dedicada.
- [ ] Revisar dependências e licenças antes de cada release.
- [ ] Adicionar contribuições e instruções para agentes em `CONTRIBUTING.md`.

## Roadmap sugerido

### Curto prazo

Priorizar a correção do fluxo `level.dat` → pasta do mundo → regiões, a indexação de JARs, a resolução completa de blockstates/modelos simples e uma primeira malha texturizada real para cubos e modelos com `elements`.

### Médio prazo

Depois, implementar atlas de texturas, transparência, variants, multipart, seleção por clique 3D, filtros por mod e exportação dos modelos reais usados no recorte.

### Longo prazo

Por fim, adicionar entidades, block entities, dimensões múltiplas, resource packs, geração de pacotes completos para Mine-imator, integração com launchers e otimizações para mundos grandes.

## Registro de decisões

- [ ] Registrar por que o formato de exportação foi escolhido.
- [ ] Registrar quais recursos do Minecraft não podem ser representados pelo Mine-imator.
- [ ] Registrar a prioridade de assets quando vanilla, mod e resource pack fornecem o mesmo caminho.
- [ ] Registrar mudanças incompatíveis no formato do manifesto.
- [ ] Registrar versões testadas do Minecraft e do Mine-imator.
- [ ] Registrar decisões de desempenho e limites de memória.
