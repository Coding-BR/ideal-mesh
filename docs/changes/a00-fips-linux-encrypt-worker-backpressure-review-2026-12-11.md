# A00 — backpressure do encrypt worker Linux no FIPS

**Objetivo:** verificar se o worker Linux aplica o descarte de dados sob backpressure e quanto o produtor síncrono pode bloquear o RX.

**Escopo/interfaces:** revisão estática do FIPS v0.5.3 no SHA registrado em P73; fila `EncryptWorkerPool`, `drop_on_backpressure`, pacer UDP e `run_rx_loop`. Nenhuma alteração de código upstream ou arquitetura no Ideal Mesh.

**Risco:** o caminho Linux ignora `drop_on_backpressure` e o retorno do pacer; sob backpressure persistente o worker pode deixar de drenar a fila e a chamada síncrona do produtor pode pausar a tarefa RX ao atingir a capacidade. A condição e duração em runtime não foram medidas.

**Aceite desta análise:** seguir sinal de descarte, retry Linux e envio à fila cheia; distinguir a política intencional de backpressure do comportamento sem prazo observado. `git diff --check`; sem build, testes ou runtime.
