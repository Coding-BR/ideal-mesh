# Registro de mudança — escopo das features observadas do Cargo (P336)

- **Data:** 14/12/2026.
- **Objetivo:** determinar se `cargo metadata` pode fornecer `resolved_features` para o perfil selecionado P292.
- **Escopo:** reconsulta offline/locked do pin Freenet e revisão das interfaces Cargo e do contrato proposto P325.
- **Resultado:** a reprodução encontrou 571 nós metadata, 534 pacotes no tree, 37 nós metadata-only, 25 pacotes com diferenças e 45 nomes de features extras no metadata. O workspace fixa `resolver = "2"`; o RFC de Cargo documenta que o campo de features do metadata mantém o resolver original e não codifica seleção de workspace, kinds dev ou relação host/target.
- **Decisão documental:** separar `cargo_metadata_features` de `cargo_tree_features`; não declarar nenhum dos dois como vetor universal de unidades compiladas. Captura de unit graph/build permanece por decidir.
- **Verificações:** consultas Cargo offline/locked, análise estática do manifest e do gerador; hashes brutos dos artefatos registrados em P336; `git diff --check` passou. Sem build, teste, Nextest ou runtime.
- **Arquitetura:** sem mudança; sem alteração de código, dependências, snapshots ou ADRs. Gate A00 e P35 continuam pendentes.
