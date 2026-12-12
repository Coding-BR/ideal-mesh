# A00 — ordenação de replies da API nativa FIPS

**Objetivo:** verificar a retenção do descritor entre replies `SCM_RIGHTS` e o tratamento de comandos em pipeline.

**Escopo/interfaces:** revisão estática de `Connection::run`, `fdpass::reply` e `native::client::Wire` no FIPS v0.5.3 fixado em P79. Nenhuma alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** protocolo permite múltiplas linhas, mas o servidor pressupõe uma reply recebida antes do comando seguinte para soltar o descritor anterior. O cliente suportado serializa as chamadas; cliente raw/custom no macOS pode não obedecer. Impacto não reproduzido.

**Aceite desta análise:** rastrear retenção e envio até o cliente e registrar a condição/plataforma. `git diff --check`; sem build, testes ou runtime.
