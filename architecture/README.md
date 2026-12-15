# Snapshot format
schema=1; version=major.minor[.patch]; kind=design or build; commit=null for design, actual source commit for build. change=human-readable summary. nodes: id (stable), label, detail, x/y/w/h (vector layout), status, evidence for non-planned nodes. edges: from/to IDs (logical dependency, not traffic). Store immutable snapshots; new versions only. Future build snapshots can be collected externally with source commit to avoid circular hashes. The atlas currently uses fixed 1200×690 initial canvas; expand layout and regenerate viewer when adding layers. No operational identities, IPs, transaction records or actual topology. Each status evidence is independently reviewed; the tool checks structure only.

v0.8: Rust native tooling is the active source candidate; HTML is an offline documentary export. Native interactive viewer remains planned. Eight design snapshots, no builds of the network. The current SVG is a documentary export of v0.8; historical v0.7 remains unchanged.

v0.9: nove snapshots de planejamento; nó audit representa o gate de seleção, não um serviço de runtime. Canvas ampliado para 1200×810; comparação 0.8→0.9. Nenhum nó implementado.

## Atlas nativo no terminal

Na raiz do projeto, execute:

~~~text
cargo run --locked -p mesh-architecture -- atlas view 0.9 0.8
cargo run --locked -p mesh-architecture -- atlas svg 0.9 mapa.svg 0.8
~~~

A versão de comparação é opcional. No visualizador, use `+` e `-` para zoom, `left`, `right`, `up` e `down` para deslocamento e `fit` para ajustar o mapa. `nodes` lista IDs, `select ID` mostra detalhes e evidências, `history` lista versões, `version V` muda a versão e `compare V` ou `compare none` altera a comparação. `export CAMINHO` salva a vista atual e `quit` encerra. Arquivos existentes não são sobrescritos.

O tamanho padrão é 80 × 20 células. As variáveis `COLUMNS` e `LINES` permitem ajustá-lo. As cores distinguem adições, alterações e remoções. As conexões representam dependências lógicas.

## Atlas gráfico

~~~text
cargo run --locked -p mesh-architecture --features desktop -- atlas desktop 0.9 0.8
~~~

Use a roda para zoom, arraste para mover e selecione componentes no mapa ou na lista. Os seletores permitem trocar e comparar versões. O painel lateral mostra evidências e permite salvar a vista em SVG em um caminho novo. O recurso exige suporte gráfico OpenGL.
