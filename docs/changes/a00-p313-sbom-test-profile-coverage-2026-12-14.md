# Registro de mudança — escopo de cache Cargo dos perfis P35 (P313)

- **Data:** 14/12/2026.
- **Objetivo:** reconciliar os SBOMs normal/build com exemplos e testes planejados.
- **Escopo:** metadados P217/P218, comandos P292/P310 e semântica oficial Cargo para dev-dependencies.
- **Resultado:** os três SBOMs correspondem aos pins/features/alvo x86_64 informados, mas excluem dev; P310 compila exemplos e P292 prevê testes, então esses caches exigem grafos suplementares. FIPS 32-bit também exige perfil/alvo próprio.
- **Proveniência:** SBOMs gerados com Rust/Cargo 1.100.1; FIPS e Freenet declaram 1.94.1 e 1.95.0. O recibo P35 deve guardar separadamente ambas as ferramentas.
- **Limites:** análise documental somente; nenhum grafo dev adicional, build, teste ou runtime foi executado. P35 e Gate A00 permanecem pendentes.