# Registro de mudança — A00-P126

- **Data:** 12/12/2026
- **Arquivos:** relatório P126, README, changelog, índices de candidatos/matriz/etapa e ficha FIPS.
- **Mudança:** revisa reação a sinais e limpeza do gateway enquanto o loop principal espera subprocesso proxy NDP.
- **Por quê:** verificar o limite de supervisão adjacente ao consumidor de eventos descrito em P125.
- **Riscos/interfaces:** `output().await` não tem timeout local no recorte; os ramos de sinais, saída NAT e falha DNS só voltam a ser avaliados depois do retorno do comando. Se ultrapassar os prazos externos, cleanup pode não concluir; cenário não reproduzido.
- **Verificação:** leitura estática do loop principal, `net.rs`, unidades de serviço e testes-fonte. Sem build, teste, sinal, comando de rede ou tráfego.
- **Critérios de aceite:** rastrear espera, reavaliação do select, cleanup e prazos externos; não inferir regra residual sem runtime.
- **Decisão:** avaliar timeout/cancelamento sem perder ordem de eventos nem cleanup; nenhuma alteração arquitetural ou em snapshots.
