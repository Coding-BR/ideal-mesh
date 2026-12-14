# Registro de mudança — observação de features pelo unit graph do Cargo (P337)

- **Data:** 14/12/2026.
- **Objetivo:** avaliar a proveniência de features por unidade para o perfil Freenet P292 sem compilar ou executar o candidato.
- **Escopo:** Cargo unit graph nightly, cargo tree para a mesma seleção, comparação com P336 e leitura do workflow Nextest fixado.
- **Resultado:** duas emissões do unit graph foram byte-idênticas. O plano tem 796 unidades, 534 Package IDs e 8.407 referências unitárias. O conjunto de packages e a união das features por package coincidem integralmente com cargo tree; 16 packages têm mais de um vetor de features entre unidades.
- **Decisão documental:** sidecar pode registrar uma observação cargo_unit_graph por invocação e preservar unidades separadas. Isso descreve o plano Cargo; não prova compilação ou execução Nextest e não reproduz filtros/binários excluídos pelo workflow.
- **Hashes:** unit graph SHA-256 0535702f882021ead1d5584fc02693c0ebc47bb6473c60551510b059e2448847; cargo tree SHA-256 71cd514813bbcf3c67bbbf0b4347c02e66523e3734639fbf87c44ea810f39f67, idêntico à saída P336.
- **Verificações:** consulta em Docker sem rede, root filesystem e entradas read-only; saída em diretório separado; emissão repetida; git diff --check passou. Sem build, teste, Nextest ou runtime.
- **Arquitetura:** sem mudança; sem código, dependências, snapshots ou ADR. P35 e Gate A00 continuam pendentes.

[Relatório P337](../analysis/A00-P337-CARGO-TEST-UNIT-GRAPH-FEATURE-OBSERVATION-2026-12-14.md).
