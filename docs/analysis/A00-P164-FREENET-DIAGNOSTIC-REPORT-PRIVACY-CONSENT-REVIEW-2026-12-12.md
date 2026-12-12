# A00 P164 — privacidade e consentimento do relatório de diagnóstico Freenet

Data: 12/12/2026.

## Objetivo e escopo

Verificar o fluxo de dados do novo comando `freenet service report` no Freenet `v0.2.177`, publicado como release mais recente consultada em 12/12/2026 e fixado ao commit `725d894a545d5c80abed12f53253413d800f336f`. O delta entre v0.2.176 e v0.2.177 é amplo; esta leitura cobre somente o comando de relatório, a allowlist de redaction e os campos da resposta de diagnósticos solicitada. Não substitui as análises anteriores nem revisa o release inteiro. Nenhum binário, teste, endpoint, upload ou dado pessoal foi usado.

## Evidência

`service report` é subcomando explícito. Sem terminal, o comando recusa antes de coletar dados, a menos que `--yes` tenha sido fornecido. Com terminal, coleta os dados localmente, imprime um resumo e pergunta se deve enviá-los; somente `y`/`yes` aceita e a resposta padrão é não. `--yes` pula a pergunta. A alternativa `--local` salva em arquivo sem upload; Unix aplica modo `0600`, enquanto outros sistemas usam a ACL/permissão padrão do sistema.

O relatório contém hostname, SO/arquitetura, versão/commit/build, logs recentes, configuração redigida, diagnóstico do nó se alcançável, estado da atualização e a descrição opcional digitada pelo usuário. As linhas de log são filtradas para 30 minutos quando têm timestamps reconhecíveis, limitadas a 2 MiB por stream; arquivos sem timestamp reconhecível entram integralmente, e o log do wrapper acrescenta até 64 KiB. A sanitização retira o nome de usuário de caminhos reconhecidos de home, mas outros caminhos permanecem e a descrição do usuário é mantida como digitada.

A configuração usa allowlist de valores escalares considerados seguros; valores não allowlisted são substituídos por `<redacted>`, e endereços de bind só são preservados quando loopback ou unspecified. TOML inválido é omitido. Um teste-fonte verifica classificação dos campos de configuração emitidos e a redaction; não foi executado.

A consulta usa WebSocket em loopback e pede `include_node_info`, `include_network_info`, `include_subscriptions`, `include_system_metrics` e `include_detailed_peer_info`; `include_subscriber_peer_ids` é falso. O JSON retornado inclui identidade/localização/uptime do nó, IDs e endereços de peers conectados, inscrições com `contract_key` e `client_id`, estados de contrato, e contagens de conexões/contratos hospedados. Com `contract_keys` vazio, o handler retorna todos os contratos hospedados, não somente os que têm inscrição ativa; os estados também carregam tamanho e contagem de subscribers. A sanitização subsequente redige configuração e nomes de usuário em caminhos, mas não remove esses IDs, endereços, chaves de contrato ou métricas do JSON de rede.

O resumo interativo identifica hostname, categorias de dados dos logs, configuração, peer ID/localização/endereço do nó, endereços de peers conectados e chaves dos contratos em que o nó está inscrito. Ele não explicita que o conjunto inclui todos os contratos hospedados, IDs dos peers conectados, `client_id` das inscrições ou as contagens de estado/atividade. O código diz que o resumo mostra as partes do relatório e o que pode identificar o usuário; a lista efetiva é, portanto, menos completa que o payload.

O endpoint padrão é HTTPS e o cliente confia também nas raízes CA do sistema operacional, inclusive para funcionar atrás de proxy com inspeção TLS. A opção `--server` aceita um destino configurável sem validação de esquema HTTPS no caminho revisto; o destino é exibido na pergunta interativa. Assim, uma configuração explícita pode escolher HTTP. Não foi consultado o serviço remoto nem sua retenção/acesso.

## Avaliação

**Limite de transparência no consentimento:** o comando não mostrou upload automático e o fluxo normal requer confirmação humana. Porém, o resumo não descreve com precisão todo o escopo do estado de contratos e alguns identificadores/métricas incluídos. O envio só ocorre após a confirmação ou uso explícito de `--yes`; a leitura não demonstra exfiltração sem esse ato.

O payload é sensível mesmo após as redactions: hostname e logs, endereços/IDs de peers, chaves de contratos hospedados/subscritos, IDs locais de inscrição e estado agregado do nó. A configuração e os nomes de usuário em caminhos recebem tratamento específico, mas logs e descrição não passam por uma revisão semântica de segredos. A retenção e os controles do destino permanecem desconhecidos. Um proxy que possua CA confiada pelo sistema pode observar o conteúdo HTTPS; o endpoint customizado pode ser HTTP.

Recomendação ao candidato: alinhar o resumo aos campos efetivos (incluindo contratos hospedados, IDs/endpoints de peers e métricas), oferecer inspeção do payload final antes do envio e restringir ou destacar claramente destinos sem HTTPS. Não classifico como vazamento automático, falha remota ou CVSS; sem mudança de nota ou adoção.

## Efeito na ficha e decisão

P164 adiciona à ficha a rota de relatório manual e o limite do resumo de consentimento. A ficha continua parcial; a matriz segue N/D e o gate A00 permanece PENDENTE. O achado não altera a avaliação separada da telemetria automática P89–P108.

## Limites

Leitura estática do commit fixado e do `freenet-stdlib 0.12.2` resolvido no lockfile. Testes-fonte foram lidos, não executados. Não se verificou o conteúdo real de logs, comportamento do CLI em runtime, envio, destino, proxy, retenção ou controle de acesso do servidor. A análise não cobre as outras mudanças do release `v0.2.177`.

## Fontes fixadas

- [Release `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) · [commit fixado](https://github.com/freenet/freenet-core/commit/725d894a545d5c80abed12f53253413d800f336f)
- [`service report` e fluxo de confirmação](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/service.rs#L139-L143) · [portão de upload](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/report.rs#L86-L198)
- [Resumo, categorias descritas e sanitização aplicada](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/report.rs#L632-L760)
- [Diagnóstico consultado e serializado pelo comando](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/report.rs#L1459-L1518)
- [Consulta vazia retorna todos os contratos hospedados](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/network_bridge/p2p_protoc.rs#L746-L805) · [campos coletados](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/network_bridge/p2p_protoc.rs#L3391-L3479)
- [Allowlist da redaction de configuração](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config/report_redaction.rs#L1-L138)
- [`NodeDiagnosticsResponse` e `NodeDiagnosticsConfig` no `freenet-stdlib 0.12.2`](https://docs.rs/crate/freenet-stdlib/0.12.2/source/src/client_api/client_events.rs#L841-L998) · [P163 — redaction de segredo em `Debug`](A00-P163-FREENET-CONFIG-SECRET-DEBUG-REDACTION-REVIEW-2026-12-12.md)
