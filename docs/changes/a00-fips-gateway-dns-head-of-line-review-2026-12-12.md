# Registro de mudança — A00-P124

- **Data:** 12/12/2026
- **Arquivos:** relatório P124, README, changelog, índices de candidatos/matriz/etapa e ficha FIPS.
- **Mudança:** analisa a serialização de consultas do listener DNS e a posição do timeout/rate limit.
- **Por quê:** continuar a revisão da superfície DNS do gateway depois do tratamento de eventos de mapping P123.
- **Riscos/interfaces:** cada consulta `.fips` espera upstream no único loop de `serve` por até 5 s; novas datagramas não são processadas por essa task até a resposta/timeout. O rate limit do pool vem depois. Risco de latência/availability condicional a upstream lento e listener acessível; não bloqueia as outras tasks do runtime.
- **Verificação:** leitura estática de `dns.rs`, `pool.rs`, testes-fonte e cenário `SERVFAIL` do script de integração. Sem build, teste, daemon, listener ou tráfego.
- **Critérios de aceite:** rastrear receive → upstream → deadline → receive seguinte; confirmar que a alocação limitada não precede o encaminhamento; revisar o que os testes fonte cobrem.
- **Decisão:** avaliar admission control antes de upstream e concorrência limitada, preservando ordem de eventos; nenhuma alteração upstream, arquitetural ou em snapshots.
