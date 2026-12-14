# A00 P275 — filtro default e sinais DEBUG do rekey FIPS

Data: 14/12/2026.

## Objetivo, escopo e critérios

Qualificar P273/P274 verificando se as mensagens DEBUG de recusa de `msg1` e abandono de rekey FMP são visíveis no filtro default do daemon e como um operador pode selecioná-las. Critérios: seguir o valor default de `node.log_level`, a construção do filtro no daemon, o override `RUST_LOG` e as diretivas por target. Risco: tratar eventos de log disponíveis em DEBUG como sinal operacional que também existe no default INFO.

## Revisão fixada

FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`, revalidado. Revisão estática da configuração, inicialização de tracing e documentação da CLI; nenhum teste, build, benchmark ou execução de daemon foi feito.

## Evidência

1. `node.log_level` é opcional; `NodeConfig::log_level()` retorna INFO quando não há valor. A referência documenta `"info"` como default. Portanto, sem `RUST_LOG` ou configuração diferente, eventos `debug!` não passam pelo filtro padrão. ([campo e default no código](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/config/node.rs#L1743-L1746), [fallback INFO](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/config/node.rs#L1812-L1824), [referência de configuração](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/docs/reference/configuration.md#L210-L218))

2. No daemon, o filtro base combina o nível configurado com diretivas para `nostr`/`nostr_sdk`; um `RUST_LOG` não vazio substitui o filtro construído pela configuração. A documentação da CLI confirma que targets não cobertos pelo override ficam sem log e recomenda incluir nível global, por exemplo `info,fips::ipv6tun=debug`. ([construção e override no daemon](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/bin/fips.rs#L217-L240), [semântica de RUST_LOG e targets](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/docs/reference/cli-fips.md#L56-L84))

3. Para diagnóstico dirigido, a forma documentada `info,<target>=debug` pode ser aplicada aos módulos dos dois eventos, por exemplo `RUST_LOG=info,fips::node::handlers::handshake=debug,fips::node::handlers::rekey=debug`. Isso mantém os demais targets em INFO e habilita as recusas/abandono citados em P273/P274. `RUST_LOG=debug` sem a limitação por target substitui também a supressão especial de `nostr_sdk`/`nostr`; o código explica que esses targets registram o JSON completo de cada evento enviado e recebido em DEBUG. ([limitação especial dos targets Nostr](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/bin/fips.rs#L217-L240), [targets documentados](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/docs/reference/cli-fips.md#L66-L84))

4. O evento de recusa local de `msg1` inclui `transport_id`, `remote_addr` e `refused_by` e é emitido diretamente em DEBUG no ramo de recusa. Logo, habilitá-lo pode gerar um evento por pacote recusado com endereço de origem. Não encontrei supressão por taxa nesse ramo. Essa opção facilita diagnóstico dirigido, mas não cria agregação nem substitui contador de baixa cardinalidade. ([ramo e campos do log de recusa](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/handshake.rs#L516-L529))

## Conclusão e limites

No default INFO, os dois sinais diretos discutidos em P273/P274 não aparecem. O operador pode habilitar `node.log_level: debug` ou diretivas `RUST_LOG` restritas aos módulos de handshake e rekey. O log do receptor contém endereço e pode repetir para cada recusa; o nível DEBUG é ferramenta de diagnóstico, não um indicador agregado de produção. Para análise sustentada ainda falta contador separado para `rate_limit`, `pending_limit` e abandono FMP.

Não inspecionei ambiente, configuração ou retenção de logs de nenhum deployment. Não foi verificado se um operador real tem acesso ao processo/configuração. Sem alteração de código, dependência, seleção, arquitetura, ADR ou snapshot; Gate A00 segue PENDENTE.
