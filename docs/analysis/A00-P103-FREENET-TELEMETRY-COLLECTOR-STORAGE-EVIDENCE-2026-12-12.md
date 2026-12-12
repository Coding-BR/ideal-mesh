# A00 P103 — evidência de armazenamento do coletor de telemetria Freenet

Data: 12/12/2026

## Escopo

Leitura de relatos públicos do upstream sobre arquivos e volume do coletor, confrontada com o código fixado do `freenet-core` `v0.2.176` (`b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`). Não houve acesso ao host/collector, leitura de dados, requisição a endpoint, build, teste ou execução de nó. Os números de produção abaixo são declarações upstream, não medições reproduzidas por esta auditoria.

## Evidência pública

- A issue [#4980](https://github.com/freenet/freenet-core/issues/4980) descreve uma amostra de 200 MB de uma rotação ativa de `/mnt/media/freenet-telemetry/logs.jsonl` em `nova`, datada de 27/07/2026. O autor informa 280.944 registros e 841 peers distintos; a amostra era majoritariamente de `service.version == 0.2.111`.
- Para uma frota então estimada em aproximadamente 1.700 peers, a issue atribui à amostra uma rotação de 5,24 GB a cada 80–95 minutos, cerca de 1.445 registros/s e 88,8 GB/dia. São extrapolações do autor a partir da amostra, não uma política de retenção documentada.
- A mesma issue soma seis streams por evento como 72,9% dos bytes medidos e calcula aproximadamente 2,9 TB/dia para 17.000 peers usando limite de 10 eventos/s por nó e média de 712 bytes. O texto apresenta esse cálculo como teto estrutural do modelo da versão medida e pergunta se disco e rotação comportariam esse cenário; não confirma capacidade, retenção nem descarte efetivos.
- Um comentário de 25/06/2026 na issue [#4145](https://github.com/freenet/freenet-core/issues/4145) analisa uma janela de 30,6 horas a partir de um arquivo rotacionado de 5 GB do coletor. Uma janela contida em um arquivo não comprova que esse seja todo o armazenamento nem define por quanto tempo outros arquivos são mantidos.

## Diferença para o commit auditado

No commit `b1676a8`, `MAX_EVENTS_PER_SECOND` limita eventos `Operational` a 10/s. Eventos de tipos periódicos fixos e `NetworkEfficiency` passam fora desse contador. O código também marca o antigo `Shadow` sub-budget como substituído por `Periodic` no #6001 ([prioridades e tipos periódicos](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L476-L599), [limite operacional](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L919-L925), [admissão](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L1680-L1723)).

Assim, a estimativa de 2,9 TB/dia da issue — baseada em dados majoritariamente da versão 0.2.111 e em 10 eventos/s totais com reserva `Shadow` de 6/s — não deve ser aplicada como teto do `v0.2.176`. Tampouco há dados comparáveis recentes nesta revisão para atualizar projeções ou calcular a capacidade da versão fixada.

## O que permanece sem comprovação

Os relatos mostram escrita em arquivo JSONL rotacionado e volume histórico. Não determinam configuração de retenção/exclusão, quantidade total de rotações preservadas, capacidade e folga atuais do disco, ACL/leitores, cópias/backup, criptografia em repouso ou desenho atual do deployment. O pipeline SDK OTel de métricas do P102 é separado; estes relatos não provam que use o mesmo host, arquivo ou política.

Para o Ideal Mesh, a existência de um coletor remoto e de arquivos brutos deve ser tratada como uma fronteira de dados. Antes de adotar telemetria semelhante, ainda precisam ser definidos campos mínimos, finalidade, aviso/opt-in, controle de acesso, retenção/exclusão, limites de volume e proteção do transporte e do armazenamento. P103 não altera a conclusão sobre exposição dos payloads em trânsito do P89 nem conclui que houve incidente ou violação.

A00 permanece PENDENTE; matriz N/D. Nenhuma mudança de arquitetura, nota ou seleção de candidato.
