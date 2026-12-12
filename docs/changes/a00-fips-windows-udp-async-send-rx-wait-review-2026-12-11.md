# A00 — espera de envio UDP no RX Windows/FIPS

**Objetivo:** rastrear o fallback Windows de envio FMP/UDP e verificar se ele aguarda readiness dentro do loop RX.

**Escopo/interfaces:** revisão estática do FIPS v0.5.3 no SHA registrado em P75, com Tokio 1.53.1 do lockfile; encrypt inline, `send_nowait`, UDP async e `run_rx_loop`. Sem alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** se o `send_to` Tokio ficar pendente aguardando socket gravável, a tarefa RX que processa o pacote não retorna ao `select!`; outros eventos do mesmo loop podem atrasar. Sem duração/impacto de runtime medidos.

**Aceite desta análise:** seguir o fallback Windows até o wrapper Tokio e o await do RX; restringir a conclusão à ausência de readiness. `git diff --check`; sem build, testes ou runtime.
