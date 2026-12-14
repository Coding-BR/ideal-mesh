# Registro de mudança — relógios do timeout idle FIPS (P365)

- **Data:** 14/12/2026.
- **Objetivo:** qualificar P364 rastreando o domínio temporal do timeout idle no FIPS v0.5.3 e no master fixado.
- **Escopo:** leitura estática dos relógios que alimentam last_activity e purge_idle_sessions.
- **Fontes:** release SHA f4a5b4a8e61e340e6be7551608109a5c399f8353; master SHA b3f89101f18eb8beeb3b25706df83231d5b9df72.
- **Resultado:** o release usa SystemTime/Unix ms no timeout; avanço do relógio pode antecipar purge e recuo pode adiá-lo via saturating_sub. O master usa SessionInstant/HostClock monotônico, imune ao ajuste civil. A mesma origem de atividade em P364 não implica o mesmo comportamento temporal. Nenhum efeito foi reproduzido.
- **Arquivos afetados:** relatório P365, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e ficha FIPS.
- **Verificação:** comparação estática dos caminhos de clock e purge em SHAs fixos; git diff --check. Nenhum build, teste, candidato ou mudança do relógio do sistema executado.
- **Arquitetura:** sem mudança; snapshots, notas, seleção, ADRs e interfaces públicas inalterados.
- **Limites:** efeitos condicionais inferidos de saturating_sub, sem runtime ou medição; P35 e Gate A00 pendentes.
