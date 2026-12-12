# A00 — alcance do alias anti-replay sob rekey FSP

**Objetivo:** verificar se o rekey padrão estabelece um limite rígido para counters recebidos no achado P82.

**Escopo/interfaces:** leitura estática dos defaults/validação de `node.rekey`, snapshot e predicado de rekey FSP, `send_counter` local, trial decrypt dos epochs e retenção de `previous` no FIPS v0.5.3 fixado em P83.

**Resultado:** o default pede rekey após 65.536 envios locais ou 120 segundos, mas o gatilho de mensagens não observa o maior counter recebido e o timer não é uma validação por pacote. A configuração não tem máximo e permite desativar/adiar os gatilhos; por isso o default reduz a exposição típica, sem impor teto de counter inbound. P82 permanece condicional. Nenhuma alteração upstream ou arquitetural no Ideal Mesh.

**Aceite desta análise:** seguir o counter usado no gatilho e o ciclo do epoch. `git diff --check`; sem build, testes ou runtime.
