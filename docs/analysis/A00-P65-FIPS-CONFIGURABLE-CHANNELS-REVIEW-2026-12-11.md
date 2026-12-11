# A00 P65 — canais configuráveis de buffer no FIPS

Data: 11/12/2026.

## Objetivo e escopo

Depois de P64, esta revisão estende a checagem de configuração aos três campos de `node.buffers`: `packet_channel`, `tun_channel` e `dns_channel`. O FIPS v0.5.3 foi lido no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Referências: [campos e defaults](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L1092-L1127), [Config::validate](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L1768-L2047), [canal transport→Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L1709-L1720), [canal TUN de app](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3674-L3696), [canal TUN do sistema](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L2048-L2054), [writer do reader TUN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/tun.rs#L810-L855), [canal DNS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L2152-L2160), [envio de identidade DNS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/dns.rs#L375-L427) e [contrato de `tokio 1.53.1::mpsc::channel`](https://docs.rs/tokio/1.53.1/tokio/sync/mpsc/fn.channel.html). Não foram executados build, testes ou runtime.

## Evidências

| Campo | Default e uso | Política quando cheio | Observação |
|---|---|---|---|
| `packet_channel` | 1024; transports entregam `ReceivedPacket` ao `rx_loop`. | Readers aguardam capacidade com `send().await`. | Limita mensagens, não o total de bytes retidos. P64 detalha essa fronteira. |
| `tun_channel` | 1024; fila TUN→Node, criada para TUN do sistema ou `enable_app_owned_tun`. | O reader do TUN do sistema usa `blocking_send`; o chamador do TUN de app recebe o sender bounded. | Pode bloquear o reader/caller sob saturação; a contagem não constitui orçamento em bytes. |
| `dns_channel` | 64; fila de identidades DNS quando o responder DNS é iniciado. | O responder usa `send().await`. | Saturação suspende esse caminho async até haver capacidade; a fila continua limitada por mensagens. |

Os três campos são `usize` com defaults positivos. Não encontrei validação de mínimo/máximo para eles em `Config::validate`; cada valor é passado diretamente a `tokio::sync::mpsc::channel`. Tokio 1.53.1 documenta panic para capacidade zero ou acima do máximo do semáforo. Assim, configuração local com um desses valores inválidos pode causar panic no ponto de criação: `Node::start` para os canais de transporte/TUN do sistema e DNS, ou `enable_app_owned_tun` para o canal TUN de app. Não é necessário um pacote remoto para alcançar essa falha.

## Resultado e limites

A ausência de validação não se restringe a `packet_channel`: cobre os três tamanhos expostos em `node.buffers`. Os canais limitam a quantidade de itens e aplicam espera/bloqueio dos produtores, mas nenhum dos knobs define orçamento agregado em bytes. As filas downstream independentes descritas em P59 e P63 permanecem fora desses limites.

Recomendação para uma integração própria: validar limites positivos e um teto operacional menor que o máximo da dependência antes de iniciar Node/TUN/DNS; definir cotas de memória por bytes para pacotes variáveis; e documentar o efeito de saturação de cada produtor. Esta revisão é somente estática, não atribui severidade e não altera o upstream.
