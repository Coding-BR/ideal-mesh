# A00 P89 — payloads da telemetria Freenet

Data: 11/12/2026

Estado: leitura estática complementar ao P26, limitada ao commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. Nenhum build, teste, binário, endpoint ou tráfego foi executado. O inventário abaixo cobre campos representativos dos caminhos de produção revisados; não é enumeração completa dos 79 tipos de evento nem de todos os produtores standalone.

## Conclusão

No perfil observado, a telemetria principal fica habilitada por padrão durante alpha e aponta a `http://telemetry.freenet.org:4318`; o operador pode desativá-la ou configurar outro endpoint. Os eventos são agrupados em OTLP/HTTP e enviados por `POST` para `/v1/logs`. O corpo OTLP contém o `event_data` serializado, e os atributos incluem `peer_id`, `transaction_id` e `event_type`.

Os exemplos de payload carregam metadados de operação que ultrapassam temporização e topologia agregada: conexões podem conter chaves públicas e endereços dos pares; PUT/GET/subscribe/update podem conter identificadores de contrato, IDs de transação, participantes e resultado; transfers carregam endereço remoto, direção, tamanho e temporização. O código revisado não mostra o corpo/estado do contrato nesses exemplos, em linha com a ajuda da configuração, mas isso não equivale a um inventário completo de todos os eventos.

Como o endpoint padrão usa HTTP sem TLS, observadores do caminho podem ler e alterar as mensagens de telemetria. A leitura estática não indica que alterar esses relatórios permita alterar operações, estado de contrato ou atualização do nó; o risco identificado é exposição e integridade do canal de telemetria. É uma fronteira de privacidade e transporte a resolver na integração, não um bypass de autenticação do protocolo Freenet.

## Campos observados

- Envelope OTLP por evento: timestamp, `peer_id` local, `transaction_id`, `event_type` e `event_data` como corpo JSON serializado. O `peer_id` derivado do nó é uma chave pública junto de endereço de socket; antes de conhecer o endereço externo, usa o endereço de listener como fallback.
- Conexão/desconexão: IDs de chave pública, endereços dos pares, iniciador, resultado/reason, latência, duração e contadores de conexão/bytes.
- Operações de contrato: PUT e update incluem `key` (chave do contrato), ID, participantes, resultado, tempos e, em alguns eventos, hash/tamanho de estado. GET e subscribe incluem chaves ou `instance_id`, participantes, resultado e rota/hops.
- Transferência: `peer_addr`, `stream_id`, direção, bytes, throughput, latência e resultado. O evento QUIC detalhado pode acrescentar `tx_id`, `peer_key` e medidas de congestionamento/transferência.
- Timeout: tipo de operação, ID da transação e peer de destino quando conhecido.

Esses campos permitem relacionar atividade e participantes ao longo do tempo. Chaves de contrato são identificadores; a presença delas pode revelar quais objetos ou serviços são consultados/atualizados, mesmo sem enviar seu estado. Endereços de socket podem conter IP e porta.

## Limites e ações para a A00

- Confirmar decisão de produto sobre opt-in/aviso, retenção, acesso ao coletor e categorias de metadados autorizadas.
- Exigir TLS para qualquer destino remoto; se um collector local HTTP for permitido, deixar explícito o limite de confiança e não inferir proteção criptográfica do endpoint.
- Aplicar minimização/allowlist por campo: avaliar remoção ou pseudonimização de chaves de contrato, IDs de transação e endereços, mantendo somente os dados necessários à observabilidade.
- Inventariar os 79 tipos e produtores standalone, inclusive campos dinâmicos e o pipeline OTel separado, antes de afirmar um limite completo de coleta.

Não atribuí severidade de vulnerabilidade, nota de matriz ou decisão de adoção. A00 continua PENDENTE.

## Evidência fixada

- Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`: [default e endpoint configurável](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5242-L5285); [tipos de evento conhecidos](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L693-L775); [envelope OTLP e envio HTTP](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L1930-L2015); [mapeamento de conexões e operações](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L2153-L2835); [mapeamento de transferências](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L2987-L3090); [campos de detalhes QUIC](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L602-L630).
- [P26 — atualização e telemetria](A00-P26-UPDATE-TELEMETRY-2026-12-11.md): defaults, updater e pipelines separados; declarou pendente a enumeração integral de `event_data`.
