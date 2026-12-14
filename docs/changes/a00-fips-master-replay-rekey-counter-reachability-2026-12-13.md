# A00 P250 — qualificação de replay/rekey no FIPS `master`

- **Data:** 13/12/2026
- **Objetivo e escopo:** revalidar no upstream `jmcorgan/fips` SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa` se os defaults de rekey impedem os counters necessários ao alias ARM32 de P205/P249.
- **Mudanças:** novo relatório P250; índice de relatórios no README; estado A00 na etapa, matriz e ficha FIPS; entrada no changelog. P249 permanece preservado como registro histórico do pin anterior.
- **Conclusão:** `messages = 65.536` inicia uma tentativa, mas `seal` continua reservando counters na sessão atual durante `Init`, `PendI` e `PendR`, recusando somente no limite `hard`. A fonte não impede o counter de ultrapassar `2^32` se não houver cutover; a viabilidade operacional não foi medida. O accounting downstream de P249 continua presente no SHA atual, com as mesmas condições e limites.
- **Verificação:** leitura estática das fontes fixadas e confirmação do SHA upstream via `git ls-remote`; `git diff --check`. Nenhum build, teste, benchmark ou tráfego foi executado.
- **Riscos/limites restantes:** não há reprodução ARM32 ou de falha/atraso de rekey, exploração de rede, bypass de AEAD ou efeito de aplicação demonstrado. Uma sessão longa sem cutover permanece condição necessária para atingir o counter alto.
- **Requisitos afetados:** rastreabilidade A00 e revisão do requisito anti-replay; nenhuma alteração normativa proposta nesta etapa.
- **Arquitetura e snapshots:** sem mudança de arquitetura; snapshots e ADRs permanecem inalterados.
