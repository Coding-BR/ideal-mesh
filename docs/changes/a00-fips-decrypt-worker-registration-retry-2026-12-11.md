# A00 — retry de registro do decrypt worker

**Objetivo:** verificar o registro do offload FMP sob pressão da fila bounded.

**Resultado:** se o `try_send(RegisterSession)` falha, a sessão não é marcada como registrada e segue de forma autenticada pelo caminho inline. Os pacotes seguintes não repetem o registro para a mesma chave; a mensagem de log que promete retry por pacote não corresponde aos call sites examinados. Efeito limitado ao offload/desempenho, sem bypass de replay demonstrado.

**Aceite desta análise:** rastrear fila, retorno de registro, gate de dispatch, fallback inline e chamadas posteriores. `git diff --check`; sem build, testes ou runtime.
