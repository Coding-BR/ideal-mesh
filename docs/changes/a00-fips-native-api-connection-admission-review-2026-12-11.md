# A00 — admissão da API nativa FIPS

**Objetivo:** avaliar limites de sessões IPC concorrentes e timeout de cliente ocioso.

**Escopo/interfaces:** revisão estática de `accept_loop`, `Connection::run`, `read_command` e cotas de flows no FIPS v0.5.3 fixado em P78. Nenhuma alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** conexão aceita gera task sem teto de concorrência, e a leitura não possui deadline de inatividade. A condição exige API habilitada e acesso local ao socket Unix; efeito limitado pelos recursos do host. `backlog` e `max_flows` limitam flows, não sessões IPC.

**Aceite desta análise:** rastrear aceitação e encerramento, separar cota de flows da cota de sessões e registrar dependências locais. `git diff --check`; sem build, testes ou runtime.
