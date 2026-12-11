# A00 — MTU por rota na API nativa do FIPS

**Objetivo:** comparar o limite anunciado para flows nativos com o MTU dinâmico por sessão e com a guarda usada pelo TUN.

**Escopo/interfaces:** leitura estática do FIPS v0.5.3 no SHA indicado em P72; `native_max_payload`, `FipsStream`, `PathMtuState`, envio FSP e filas pendentes. Nenhuma alteração de código upstream ou arquitetura no Ideal Mesh.

**Risco:** a API nativa comunica e confere o teto local do transporte, enquanto o TUN aplica MTU menor aprendido por sessão. A API nativa e seus flows não atualizam ou aplicam esse valor dinâmico; efeito nos próximos links não foi medido.

**Aceite desta análise:** seguir o máximo desde o cálculo até cliente e envio; comparar o caminho TUN; separar a diferença de código de efeitos de rede não observados. `git diff --check`; sem build, testes ou runtime.
