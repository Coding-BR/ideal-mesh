# A00 P367 — busca ampliada de testes de relógio idle no FIPS v0.5.3

Data: 14/12/2026. Revisão estática da árvore Rust completa do FIPS no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`; nenhum teste, build ou candidato foi executado.

## Objetivo e aceite

Ampliar o limite declarado em P366 e verificar se há, em outro módulo de teste do release, cobertura de salto do relógio civil ligada ao purge idle de sessão.

Aceite:

1. Fixar e confirmar o SHA efetivamente examinado.
2. Localizar todas as referências de código Rust a `purge_idle_sessions` e os testes que o chamam.
3. Buscar hooks ou casos de teste de alteração do relógio no conjunto Rust.
4. Examinar o falso positivo mais próximo: teste de rekey/cutover descrito como posterior ao timeout idle.
5. Manter a conclusão limitada a leitura-fonte; não alterar nota, seleção, pin ou upstream.

## Escopo, método e riscos

- **Escopo:** arquivos `*.rs` da árvore completa do release v0.5.3 fixado, com foco nas referências ao purge e nos testes `src/node/tests`.
- **Método:** checkout somente leitura no SHA indicado e busca lexical com ripgrep por `purge_idle_sessions`, `step_wall`, `wall.clock.step`, `system.clock.step`, `clock.adjust`, `mock.clock`, `fake.clock` e `set_system_time`.
- **Fora do escopo:** executar binários/testes, mudar o relógio do host, revisar workflows externos ou inferir comportamento de runtime.
- **Risco/limite:** buscas lexicais podem não reconhecer uma abstração indireta ou nomeada de outra forma. O resultado não prova comportamento de CI nem inexistência absoluta de uma técnica não textual.

## Evidência

| Área | Resultado na árvore fixada |
|---|---|
| Pin | `git rev-parse HEAD` no checkout de análise retornou `f4a5b4a8e61e340e6be7551608109a5c399f8353`. |
| Referências ao purge | As chamadas de teste estão em `src/node/tests/session.rs`: idle expirada/ativa, estado initiating, limpeza de pacotes, timeout zero, atividade MMP e um precondicionamento de MTU. Os valores de `now_ms` são fornecidos diretamente. [Casos idle](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L3584-L3767) · [Uso no caso de MTU](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L5648-L5675) |
| Outras menções | `src/node/tests/disconnect.rs` menciona `purge_idle_sessions` apenas num comentário sobre prazo futuro; não chama o método. As chamadas executáveis localizadas no diretório de testes permanecem em `session.rs`. |
| Hooks de relógio em Rust | Os padrões dirigidos de mudança/injeção de relógio não aparecem nos testes. As poucas correspondências de “wall-clock step” fora dos testes são comentários de monotonicidade em `node/bloom.rs` e módulos `nostr`, sem relação com purge de sessão. |
| Teste de cutover após silêncio | `test_silent_peers_cutover_still_lands_after_the_idle_timeout_has_passed` retrodata `rekey_completed_ms`, chama `record_peer_rekey(stamp)` e depois `check_session_rekey`; verifica a recepção do primeiro frame no novo epoch. Não chama `purge_idle_sessions`. [Teste de cutover](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L9063-L9172) |

## Conclusão estática

P367 amplia P366: na árvore Rust do release v0.5.3, não localizei outro teste-fonte que mude ou injete o relógio civil para exercitar o purge idle. A cobertura dirigida do purge usa valores temporais explícitos; o teste de cutover após silêncio cobre estado de rekey pending e não executa o sweep de sessões ociosas. A conclusão é mais ampla que a busca inicial em P366, mas continua limitada ao source Rust e às expressões investigadas. Ela não demonstra falha de runtime, teste que falha ou resultado de CI do candidato.

Sem mudança de arquitetura, requisito, nota, seleção, snapshot, ADR, interface, pin ou código upstream. P35 e Gate A00 continuam pendentes.

## Referências locais

- [P366 — cobertura do relógio civil nos testes de sessão](A00-P366-FIPS-IDLE-WALL-CLOCK-TEST-COVERAGE-2026-12-14.md).
- [P365 — domínio do relógio no purge idle](A00-P365-FIPS-SESSION-IDLE-CLOCK-DOMAIN-RECHECK-2026-12-14.md).
