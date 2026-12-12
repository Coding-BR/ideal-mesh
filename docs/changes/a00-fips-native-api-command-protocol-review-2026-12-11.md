# A00 — protocolo de comandos da API nativa FIPS

**Objetivo:** revisar tamanho de entrada, parsing dos comandos e o gate de depuração da API nativa.

**Escopo/interfaces:** revisão estática do FIPS v0.5.3 no SHA de P77; leitor de linhas, `Request`, `native::protocol`, handlers e `debug_commands`. Sem alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** não foi identificado bypass de parsing no escopo. A API usa permissão local do socket; se o gate de debug for ligado, `stats`, `inject` e `arrive` têm alcance node-wide, como documentado. Ambos os recursos são opt-in/desligados por padrão.

**Aceite desta análise:** rastrear limites e validações até os handlers, explicitar a autoridade local e deixar separada a revisão de ACL/runtime. `git diff --check`; sem build, testes ou runtime.
