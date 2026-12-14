# A00 P301 — rechecagem do acesso ao estado de contratos no Freenet v0.2.177

Data: 14/12/2026. **Leitura estática do commit `725d894a545d5c80abed12f53253413d800f336f`; nenhum teste, build, peer ou execução de runtime foi iniciado.**

## Escopo

P301 revalida a conclusão de P50, feita sobre `v0.2.176` (`b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`), contra o pin atual da ficha: Freenet core `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`. A pergunta é se o caminho de GET e a leitura local por delegates passaram a impor confidencialidade/ACL por contrato.

O whitepaper upstream continua definindo estados de contrato como públicos e replicados; dados que precisem permanecer privados entre dispositivos devem ser cifrados no nível da aplicação antes de entrar no estado compartilhado. Delegates mantêm segredos locais, mas isso não torna privado o estado de contrato que podem ler. [Modelo de contratos e delegates, §§3.2–3.3](https://freenet.org/pdf/freenet-whitepaper.pdf#page=4) · [P50 — análise do pin anterior](A00-P50-FREENET-CONTRACT-STATE-CONFIDENTIALITY-REVIEW-2026-12-11.md)

## Rechecagem do caminho de leitura

No wire format atual, `GetMsg::Request` contém ID de transação, `ContractInstanceId`, flag para buscar o contrato, HTL, filtro de peers visitados e flag de subscription. A resposta `Found` contém `ContractKey` e `StoreResponse`. Não há campo de grant, token ou identidade autorizada por contrato nesses tipos. [Tipos e mensagens GET no commit fixado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/get.rs#L96-L150)

O despacho de rede rejeita GET para contratos na ban-list e, nos demais casos, inicia o relay. A ban-list é um bloqueio operacional do contrato; o trecho não a usa como ACL de leitura por origem ou usuário. [Gate da ban-list e despacho relay](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node.rs#L2067-L2118)

O GET iniciado por delegate tenta primeiro o estado local e, na ausência dele, pode buscar na rede. A host function `local_contract_state` resolve o code hash, consulta o armazenamento pelo contrato e copia os bytes armazenados; o trecho não verifica uma ACL entre o delegate chamador e o contrato. Isso confirma que a API local não é uma fronteira de confidencialidade de estado compartilhado. [GET do delegate e fallback de rede](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract.rs#L2382-L2475) · [Leitura local de estado pelo delegate](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/native_api.rs#L1741-L1764)

## Consequência para P292-FRE-03

A observação de P50 persiste no release atual: estado compartilhado Freenet deve ser tratado como público para fins de confidencialidade. Isso é compatível com o modelo declarado pelo protocolo, não uma vulnerabilidade confirmada. Cifra de transporte hop-by-hop não oculta o estado do peer que termina a conexão e o hospeda. [Limite de confidencialidade hop-by-hop, §6](https://freenet.org/pdf/freenet-whitepaper.pdf#page=17)

P292-FRE-03 deve, portanto, separar invariantes de replicação/recuperação dos requisitos de privacidade da aplicação. Para conteúdo privado, a evidência de bancada deve usar dados sintéticos marcados e demonstrar que o marcador não aparece em claro no estado persistido, tráfego/replicação, logs ou payloads de telemetria, que o destinatário autorizado o recupera e que quem não tem a chave não consegue decifrá-lo. As chaves e sua distribuição/revogação pertencem à camada da aplicação. O inventário de egress e o teste de opt-out continuam separados: a telemetria principal ainda vem ligada por padrão segundo P262, enquanto probes têm gates próprios em P264. [P262 — precedência e default da telemetria principal](A00-P262-FREENET-TELEMETRY-OPT-OUT-PRECEDENCE-RECHECK-2026-12-13.md) · [P264 — probes opt-in](A00-P264-FREENET-PROBE-OPT-OUT-PRECEDENCE-RECHECK-2026-12-14.md)

O escopo estático consultado não substitui análise de todos os consumidores nem prova comportamento em runtime. Nenhum teste/build foi executado. Não muda nota, matriz ou adoção; Gate A00 permanece PENDENTE.
