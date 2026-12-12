# Registro de mudança — A00-P125

- **Data:** 12/12/2026
- **Arquivos:** relatório P125, README, changelog, índices de candidatos/matriz/etapa e ficha FIPS.
- **Mudança:** rastreia backpressure no canal limitado de eventos de mapping até a resposta DNS.
- **Por quê:** verificar o caminho após o upstream identificado em P124 e separar espera por eventos da espera por resposta upstream.
- **Riscos/interfaces:** canal Tokio de 64 eventos; o handler DNS aguarda envio, e o consumidor processa proxy NDP em série via subprocessos `ip` sem timeout observado no recorte. Efeito condicional a fila cheia e consumidor local lento; não foi reproduzido.
- **Verificação:** leitura estática de `dns.rs`, `fips-gateway.rs`, `net.rs`, `pool.rs` e testes-fonte. Sem build, teste, daemon, listener ou tráfego.
- **Critérios de aceite:** rastrear emissão, capacidade, consumo e resposta; limitar o achado à saturação possível; verificar que ADRs/snapshots não mudaram.
- **Decisão:** medir operação `ip` e avaliar política de backpressure/timeout, preservando ordem de eventos; nenhuma alteração arquitetural ou em snapshots.
