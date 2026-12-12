# A00 P167 — revisão do isolamento de delegates Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar a mudança da release `v0.2.177`/PR #6821 sobre entrega de pushes de delegates e `UnregisterDelegate`.
- **Escopo:** fonte fixada no commit `725d894a545d5c80abed12f53253413d800f336f`; client API/WebSocket, roteamento, origem de inscrições e executor. Tag anotada, sem assinatura verificável.
- **Resultado:** pushes iniciados pelo nó são filtrados por app servido e, em modo hospedado, por usuário. Conexões remotas não recebem esses pushes. Apps locais attested não removem o delegate compartilhado. Em modo hospedado, a limpeza é por usuário, podendo interromper registros dos demais apps desse usuário para a chave.
- **Limites:** loopback não autentica usuário e pode incluir proxy co-localizado; cliente local sem app ID recebe todo push em modo não hospedado. Inscrições anteriores à mudança não têm dono; herança de delegate filho é em memória; builds sem `redb` não persistem a associação.
- **Verificação:** leitura estática do código e testes-fonte. O PR informa 11.651 testes aprovados, não reproduzidos aqui. Sem build, testes, fuzzing, proxy ou rede executados.
- **Decisão:** nenhuma nota/dependência muda; matriz N/D, Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** `docs/analysis/A00-P167-FREENET-DELEGATE-PUSH-AND-UNREGISTER-SCOPE-REVIEW-2026-12-12.md`.
