# A00 P298 — critérios de teste FIP-03 para o release FIPS v0.5.3

Data: 14/12/2026. **Ajuste documental de P292 com base na leitura estática de P296/P297; nenhum teste ou build foi criado ou executado.**

## Motivo da revisão

A formulação original de P292-FIP-03 pedia separar gatilho soft/rekey de hard stop. Esses termos refletem o caminho FMP do master revisto em P250/P268; não descrevem os campos do pin de release v0.5.3. No release, o core usa o tempo da sessão e o contador local de envio para iniciar uma negociação; a rotina do nonce só recusa em u64::MAX. P297 também rastreia que esgotar retransmissões abandona o handshake sem substituir a NoiseSession atual. Isso não é evidência de retries prolongados ou de uma frequência operacional. [P297 — caminho do release](A00-P297-FIPS-V053-FMP-COUNTER-REKEY-REACHABILITY-2026-12-14.md) · [P296 — replay ARM32](A00-P296-FIPS-V053-ARM32-REPLAY-PRODUCTION-PATH-2026-12-14.md).

## Critérios propostos para P292-FIP-03

| Camada | Caso dirigido futuro | O que a evidência pode concluir |
|---|---|---|
| Aritmética da ReplayWindow | Em runtime com usize de 32 bits, aceitar counter 0, avançar/aceitar 8192, aceitar 2^32+1 na janela e então consultar counter 0 novamente. | Comportamento da janela no alvo real de 32 bits. O teste do helper não modela AEAD nem prova sozinho o caminho de produção. |
| Recepção FMP autenticada | Usar sessão e frames de teste com chaves efêmeras; passar pelo cabeçalho, AAD, decrypt worker e ReplayWindow. Primeiro aceitar o frame de counter alto; depois reapresentar o frame antigo válido. Confirmar que autenticação inválida não avança a janela. | Resultado do caminho de recepção FMP. A fixture não prova que um peer honesto chegue naturalmente ao counter sem cutover. |
| Envio e retries FMP | Com um seam exclusivo de teste para iniciar perto de 2^32, manter uma sessão ativa durante rekey pendente, esgotar a política de msg1 e observar envio/counter antes e depois do abandono. Separadamente, completar um cutover e observar o nonce da sessão nova. | Semântica local de envio, abandono e cutover. Um counter artificialmente inicializado cobre o caminho, mas não demonstra bilhões de envios nem alcançabilidade temporal normal. |
| Limite terminal do nonce | Exercitar o erro de overflow em u64::MAX como caso independente. | Limite terminal de nonce; não o tratar como proteção perto de 2^32. |

O recibo precisa vincular os resultados ao SHA f4a5b4a8e61e340e6be7551608109a5c399f8353, registrar alvo executado, largura efetiva de usize, epoch/sessão, counters locais e recebidos, chaves somente de teste e estado antes/depois de retry, autenticação e cutover. A bancada ARM32 deve ser isolada conforme P35. Clippy, cross-compilation, snapshot do core ou execução apenas em 64 bits não fecham o caso.

## Efeito sobre o plano e limites

P292-FIP-03 passa a nomear os gatilhos reais do release e separa evidência de helper, recepção autenticada e envio/rekey. P292-FIP-01 continua exigindo a regressão da janela em ARM32; os dois casos não são substitutos. FSP permanece na análise P83, e os resultados do master continuam separados.

Esta revisão não altera score, candidato, arquitetura ou estado de gate. Matriz N/D; Gate A00 PENDENTE. Ainda faltam decisões de escopo G1, preparação e revisão da bancada, execução em runtime ARM32 e revisão humana. [P35 — bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md).
