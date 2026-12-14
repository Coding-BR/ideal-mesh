# Registro de mudança — seam temporal dos testes idle FIPS master (P368)

- **Data:** 14/12/2026.
- **Objetivo:** esclarecer se os testes de relógio do master mudam o relógio do SO ou usam hooks simulados.
- **Escopo:** leitura estática de `time/mod.rs` e dos testes idle no SHA `b3f89101f18eb8beeb3b25706df83231d5b9df72`.
- **Resultado:** `step_wall` soma um offset `cfg(test)` à leitura `wall_ms`; não altera `SystemTime`. `advance` move o tempo monotônico injetado em `HostClock`. Os hooks são por thread, e os testes chamam o purge diretamente; não exercitam o tick loop/worker multi-thread nem simulam uma alteração real do relógio do host. P366 foi qualificado para explicitar esse alcance.
- **Arquivos afetados:** relatório P368, este registro, relatório P366 e seus resumos em README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e ficha FIPS.
- **Verificação:** comparação estática das fontes no SHA fixado e `git diff --check`. Nenhum teste, build, candidato ou relógio do host executado/alterado. CI automática do Ideal Mesh não valida esse comportamento upstream.
- **Arquitetura:** sem mudança; snapshots, ADRs, requisitos, notas, seleção, interfaces e pins inalterados.
- **Limites:** a evidência demonstra a estrutura do harness e das chamadas unitárias, não o resultado de runtime nem a reação do SO.
