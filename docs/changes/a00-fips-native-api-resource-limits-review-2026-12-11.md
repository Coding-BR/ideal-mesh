# A00 — limites de recursos da API nativa FIPS

**Objetivo:** rastrear os tetos de `backlog` e `max_flows` até os canais e recursos criados pela API nativa.

**Escopo/interfaces:** revisão estática do FIPS v0.5.3 no SHA de P76; configuração, registry, listener local, socket pairs e `mpsc::channel` Tokio 1.53.1. Sem alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** `backlog` só tem piso validado, mas dimensiona canal e buffer; valor extremo pode causar panic na task que atende `listen`. `max_flows` limita contagem, sem orçamento agregado de memória. Defaults são 16/256 e a API permanece desativada por padrão.

**Aceite desta análise:** seguir configuração até alocações/canais e restringir impacto à configuração extrema/API habilitada. `git diff --check`; sem build, testes ou runtime.
