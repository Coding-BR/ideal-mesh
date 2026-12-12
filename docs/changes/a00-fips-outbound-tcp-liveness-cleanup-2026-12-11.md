# A00 — lifecycle de conexões TCP outbound após link-dead

**Objetivo:** verificar se o reap de liveness do Node fecha o socket TCP outbound do peer que parou de enviar frames.

**Resultado:** link-dead e Disconnect remoto removem peer, Link e endereços do estado do Node, mas não chamam `close_connection`; restart autenticado usa a mesma remoção; o reader outbound usa `deadline: None` e a conexão continua no pool enquanto o socket não fechar. Reconnect só ocorre para configuração com `auto_reconnect`; eventual retry pode reutilizar a conexão antiga. Retenção depende do endpoint, do SO e do keepalive; sem reprodução ou medição.

**Aceite desta análise:** rastrear reap, remoção do peer, reader TCP, pool e política de retry. `git diff --check`; sem build, testes ou runtime.