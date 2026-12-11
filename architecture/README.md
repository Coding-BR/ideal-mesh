# Snapshot format
schema=1; version=major.minor[.patch]; kind=design or build; commit=null for design, actual source commit for build. change=human-readable summary. nodes: id (stable), label, detail, x/y/w/h (vector layout), status, evidence for non-planned nodes. edges: from/to IDs (logical dependency, not traffic). Store immutable snapshots; new versions only. Future build snapshots can be collected externally with source commit to avoid circular hashes. The atlas currently uses fixed 1200×690 initial canvas; expand layout and regenerate viewer when adding layers. No operational identities, IPs, transaction records or actual topology. Each status evidence is independently reviewed; the tool checks structure only.

v0.8: Rust native tooling is the active source candidate; HTML is an offline documentary export. Native interactive viewer remains planned. Eight design snapshots, no builds of the network. The current SVG is a documentary export of v0.8; historical v0.7 remains unchanged.

v0.9: nove snapshots de planejamento; nó audit representa o gate de seleção, não um serviço de runtime. Canvas ampliado para 1200×810; comparação 0.8→0.9. Nenhum nó implementado.
