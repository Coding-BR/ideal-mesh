# A00 — restart do registry da API nativa FIPS

**Objetivo:** revisar a limpeza de flows/listeners nativos ao parar e reiniciar o mesmo Node.

**Escopo/interfaces:** leitura estática de `NodeState::can_start`, `Node::start`, teardown e `native::registry::Registry` no FIPS v0.5.3 fixado em P81. Nenhuma alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** `Stopped` permite novo start, mas o campo Registry é criado nos construtores e não é limpo no caminho de stop/start; portas antigas podem continuar ocupadas. Sink/FDs antigos podem sobreviver, mas efeito de entrega não foi demonstrado. API opt-in.

**Aceite desta análise:** rastrear persistência das entradas e decisão de bind/deliver. `git diff --check`; sem build, testes ou runtime.
