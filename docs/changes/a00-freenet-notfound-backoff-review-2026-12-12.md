# A00 P173 — revisão do backoff de ausências GET/SUBSCRIBE

- **Data:** 12/12/2026
- **Objetivo:** revisar os PRs Freenet #6807 e #6817 no comportamento final da v0.2.177.
- **Escopo:** evidência de ausência, limiar/janelas, limpeza no store, coalescimento de SUBSCRIBE, efeitos locais, contadores e limites; fonte fixada em `725d894a545d5c80abed12f53253413d800f336f`.
- **Resultado:** a chave só arma com três NotFound conclusivos em 120 s; a primeira janela é 10 s ±20%, cresce até 240 s e reinicia após 480 s sem ausência. O cache por nó/chave reduz caminhadas repetidas, mas pode atrasar outro app local se o registro vier de uma aplicação ou execução anterior. SUBSCRIBEs concorrentes compartilham uma caminhada quando há resultado conclusivo.
- **Pontos a acompanhar:** GET cliente suprimido ainda escreve INFO por pedido com transaction ID e `instance_id`, sem rate limit visível nesse call site. A checagem de capacidade `contains_key`/`len` é separada da inserção; inserções concorrentes podem ultrapassar temporariamente 4.096 entradas. O teste-fonte de bound é sequencial, então a corrida não foi coberta nem medida. NotFound de overload/admission não é distinguível no protocolo.
- **Verificação:** leitura estática de código e testes-fonte selecionados; nada foi executado. O PR #6817 declara 11.558 testes de biblioteca e 275 de simulação aprovados; sem build, tráfego ou benchmark local. Tag sem assinatura verificável.
- **Decisão:** nenhuma nota ou dependência muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P173-FREENET-NOTFOUND-BACKOFF-REVIEW-2026-12-12.md](../analysis/A00-P173-FREENET-NOTFOUND-BACKOFF-REVIEW-2026-12-12.md).
