# ModMator — Checklist do importador de mundos Minecraft

> Documento de continuidade para agentes que trabalharem neste projeto. Atualize as caixas de seleção e a seção de estado atual após cada mudança relevante.

## Objetivo do projeto

Transformar o ModMator em um importador real de mundos Minecraft Java para o Mine-imator:

1. Selecionar a pasta do mundo ou diretamente o arquivo `level.dat`.
2. Ler os metadados do mundo a partir de `level.dat`.
3. Localizar e ler os chunks reais em `region/r.x.z.mca`.
4. Visualizar o recorte em 3D com a geometria e as texturas reais do Minecraft.
5. Resolver modelos, blockstates e texturas vanilla e de mods.
6. Exportar um cenário compatível com o Mine-imator e os assets modded auxiliares.

## Regras importantes

- O arquivo correto é `level.dat`; `leveldata.dat` não é o nome padrão do Minecraft.
- `level.dat` contém metadados, mas não contém todos os blocos do terreno.
- Os blocos do mundo ficam nos arquivos `region/r.x.z.mca`.
- Para importar um mundo completo, nunca descartar a pasta pai de `level.dat`.
- Um `.schematic` sozinho não registra automaticamente modelos customizados de mods no Mine-imator.
- Modelos e texturas modded precisam ser exportados como assets auxiliares e documentados em um manifesto.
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
- [ ] A associação automática de assets modded no Mine-imator ainda não está resolvida.
- [ ] Entidades e block entities ainda não são visualizadas/exportadas integralmente.
- [ ] Resource packs ainda não são tratados como fonte prioritária de assets.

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

- [ ] Ler `assets/<namespace>/blockstates/<name>.json`.
- [ ] Resolver `variants` de acordo com o estado do bloco.
- [ ] Resolver `multipart`.
- [ ] Resolver listas de modelos aleatórios de forma determinística.
- [ ] Aplicar `x`, `y`, `uvlock` e rotações.
- [ ] Informar blockstates ausentes.
- [ ] Criar testes para variantes e multipart.

## Modelos

- [ ] Ler `assets/<namespace>/models/block/*.json`.
- [ ] Resolver `parent` recursivamente.
- [ ] Resolver `textures` herdadas.
- [ ] Resolver referências `#texture`.
- [ ] Converter `elements` em faces 3D.
- [ ] Aplicar `from`, `to`, `rotation`, `origin` e `rescale`.
- [ ] Tratar modelos sem `elements` que dependem do parent.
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
- [ ] Renderizar faces reais dos modelos resolvidos.
- [ ] Usar atlas texturizado na GPU ou backend apropriado.
- [ ] Renderizar transparência/cutout com ordem adequada.
- [ ] Aplicar iluminação básica por face.
- [ ] Aplicar ambient occlusion opcional.
- [ ] Mostrar modelos não cúbicos corretamente.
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
