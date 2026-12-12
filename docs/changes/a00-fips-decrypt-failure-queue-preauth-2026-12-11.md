# A00 — relatórios de falha AEAD antes da autenticação

**Objetivo:** corrigir o escopo de P63 e determinar se o canal unbounded do decrypt worker pode receber eventos de tráfego inválido.

**Resultado:** além dos buffers plaintext autenticados, o mesmo canal recebe `DecryptFailure` após AEAD inválida. Um índice FMP ativo em header claro chega ao worker antes da autenticação em UDP e em conexões aceitas por uma instância TCP. O contador atribuído ao peer só gera aviso, não o remove. O risco de fila/CPU é condicional a listener ativo, índice conhecido/observável, workers ativos e produção acima do consumidor; sem reprodução ou medição.

**Aceite desta análise:** seguir header, lookup, despacho, falha AEAD, evento e consumidor. `git diff --check`; sem build, teste ou runtime.
