# Registro de mudança — receive counter e rekey no FIPS `master` (P375)

- **Data:** 14/12/2026.
- **Objetivo:** revalidar P83/P250/P251 após a refatoração do FIPS `master` para `fips-core`.
- **Escopo:** fluxo estático FMP header → `FrameHint` → replay check → AEAD → mark; predicados de rekey e hard limit; resumos da ficha A00.
- **Resultado:** counter remoto é u64 do header e, acima do highest, passa no replay check exceto `u64::MAX`; só é marcado após autenticação. `messages`, `soft` e `hard` observam `session.sent()` (TX local), não o counter de RX. Counter alto autenticado pode mover a janela; impacto depende de peer com chave e frames atrasados. Não é bypass sem autenticação e não prova indisponibilidade em deployment.
- **Arquivos afetados:** relatório P375, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e FICHA-FIPS.
- **Verificação:** leitura estática de `wire.rs`, `encrypted.rs`, `epoch.rs`, `keys.rs`, `machine.rs`, `params.rs` e testes Noise no SHA `b3f89101f18eb8beeb3b25706df83231d5b9df72`; confronto com P83/P250/P251. Nenhum teste, build, emulação, script ou candidato executado/alterado.
- **Arquitetura:** sem mudança; ADRs, snapshots, requisitos, dependências, interfaces, pins, notas e seleção inalterados.
- **Limites:** efeito operacional, fluxo de reordenação, recovery e interop não foram executados; policy de gap máximo requer decisão separada. P35 e Gate A00 seguem pendentes.
