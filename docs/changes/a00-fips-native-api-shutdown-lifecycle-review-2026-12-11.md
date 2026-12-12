# A00 — lifecycle de shutdown da API nativa FIPS

**Objetivo:** verificar se o listener IPC é encerrado junto com o RX loop e com o Node.

**Escopo/interfaces:** revisão estática do startup do RX loop, `NativeApi::accept_loop`, `Drop` e `Node::finish_shutdown` no FIPS v0.5.3 fixado em P80. Nenhuma alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** task do listener é detached, sem token de cancelamento ou `JoinHandle` supervisionado. Com o runtime do host ainda ativo, o socket pode continuar ouvindo após o Node parar e bloquear um novo bind do mesmo caminho. API desativada por padrão; sem reprodução.

**Aceite desta análise:** rastrear propriedade do listener, término do RX loop e cleanup do socket. `git diff --check`; sem build, testes ou runtime.
