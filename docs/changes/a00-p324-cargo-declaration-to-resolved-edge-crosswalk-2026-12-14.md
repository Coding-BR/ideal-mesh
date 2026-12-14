# Registro de mudança — crosswalk Cargo metadata/resolve (P324)

- **Data:** 14/12/2026.
- **Objetivo:** especificar a associação das declarações Cargo aos Package IDs resolvidos antes de implementar o sidecar.
- **Evidência:** metadata P321/Linux SHA-256 `F8E962C06644423327DB0019AB651DE78BF0C311B85C5187C10EF93D946706CD`; 571 pacotes/nós, 1.856 relações kind+target sem chave resolvida duplicada.
- **Resultado:** a chave por `resolve.nodes[].deps[].name` deixa 2 aliases sem correspondência; pacote de destino/source/kind/target deixa 14 declarações candidatas múltiplas até aplicar `req`. Exigir um Package ID de destino por declaração, preservar declarações convergentes e falhar fechado em destino ausente/ambíguo.
- **Limites:** análise estática; sem build/teste/runtime. Nenhuma dependência, arquitetura, snapshot ou ADR alterado.
- **Verificações:** hash da metadata recalculado; `git diff --check` passou; sem build/teste.
