# A00 P2 — revisão estática de chamadas e alcance

Data: 11/12/2026
Estado: alcance parcialmente mapeado; gate A00 pendente; nenhum candidato aprovado.

## Escopo e método

Esta rodada rastreia, nos mesmos commits fixados pela P0, alguns caminhos de entrada e chamadas associadas aos advisories encontrados na P1. A leitura foi feita em código-fonte e metadados já baixados; não houve compilação, execução de binários upstream, teste, fuzzing, benchmark ou tráfego de rede. Nenhum código ou dependência foi alterado no Ideal Mesh.

| Projeto | Release e commit revistos |
|---|---|
| FIPS | v0.5.3 — `f4a5b4a8e61e340e6be7551608109a5c399f8353` |
| Freenet core | v0.2.176 — `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` |
| rust-libp2p | v0.57.1 — `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` |

Os links a seguir apontam aos commits fixos, não a branches móveis. A análise é parcial e não constitui auditoria de segurança.

## FIPS

### Negentropy e eventos Nostr

O runtime cria assinaturas Nostr para sinais e anúncios usando `subscribe_to`. Não foi encontrada chamada a `Client::sync` no runtime examinado. No `nostr-sdk` fixado, `sync` é uma API separada que inicia reconciliação Negentropy; a assinatura normal não demonstra, por si só, que o caminho Negentropy do crate seja alcançável pelo FIPS. Portanto, o RUSTSEC-2026-0365 permanece como dependência presente, mas seu caminho vulnerável não foi estabelecido nesta aplicação. [Assinaturas do FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/nostr/runtime.rs#L1132-L1158) · [API de sincronização do nostr-sdk 0.44.1](https://github.com/rust-nostr/nostr/blob/v0.44.1/crates/nostr-sdk/src/client/mod.rs#L675-L705) · [RUSTSEC-2026-0365](https://rustsec.org/advisories/RUSTSEC-2026-0365.html)

Os eventos remotos de sinalização e anúncio são desserializados em structs tipadas (`TraversalAnswer`, `TraversalOffer` e `OverlayAdvert`). Não encontrei nesses pontos `serde_json::Value` ou `RawValue`; assim, os advisories de serde_json que dependem desses formatos específicos não tiveram uma entrada vulnerável demonstrada nesta revisão. Isso não exclui outros caminhos, crates ou recursos. [Sinais tipados](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/nostr/runtime.rs#L948-L971) · [Anúncio tipado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/nostr/runtime.rs#L1849-L1865)

### Tokio `AsyncFd`

Foram localizadas três construções de `AsyncFd` em código de produção: uma recebe `OwnedFd`; outra consome um wrapper proprietário `socket2::Socket`; a implementação Ethernet encapsula o descritor em `PacketSocket`, que mantém a propriedade e o fecha no `Drop`. Esse padrão reduz a correspondência com o cenário de descritor arbitrário/sem posse descrito pelo RUSTSEC-2026-0386. Os pontos são Unix/Linux e alguns transportes são opcionais; esta leitura não prova a segurança de todos os ciclos de vida nem de todos os alvos. [Seqpacket](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/seqpacket.rs#L198-L212) · [UDP Unix](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/unix.rs#L34-L45) · [Ethernet](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/ethernet/io.rs#L118-L128) · [RUSTSEC-2026-0386](https://rustsec.org/advisories/RUSTSEC-2026-0386.html)

## Freenet core

### Zstd em mensagens de rede

O caminho P2P de entrada chama `maybe_decompress_net_message_async` com o limite `MAX_STREAM_TOTAL_BYTES`. O decoder usado por frame é novo, recebe `WindowLogMax`, limita bytes de saída e rejeita dados após o frame. Não foi encontrado nesse caminho o reuso de contexto via `with_context` que é a condição central do RUSTSEC-2026-0391; também não foi encontrada chamada a `CCtx::try_clone`, requisito do RUSTSEC-2026-0402. A constante de limite acompanha o tamanho máximo de estado/mensagem e pode ser grande: “limitado” aqui não significa um teto pequeno de memória ou custo. Os demais advisories de zstd-safe ainda precisam de revisão API por API. [Decoder e limite de janela](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/wire_compression.rs#L92-L96) · [Decoder novo por chamada](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/wire_compression.rs#L176-L185) · [Decodificação limitada](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/wire_compression.rs#L306-L365) · [Chamada no protocolo P2P](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/network_bridge/p2p_protoc.rs#L4878-L4892) · [RUSTSEC-2026-0391](https://rustsec.org/advisories/RUSTSEC-2026-0391.html) · [RUSTSEC-2026-0402](https://rustsec.org/advisories/RUSTSEC-2026-0402.html)

### JSON no servidor local

As rotas de concessão de app limitam o corpo a 4 KiB e desserializam tipos concretos; em `create_request`, a barreira para cliente nativo é verificada antes do parse. A rota de limite de banda também usa 4 KiB e desserializa `BandwidthLimitRequest`. O `serde_json::Value` encontrado em `client_api/v1.rs` está dentro de um módulo `#[cfg(test)]`; outros usos encontrados ficam em leitura de configuração local ou em resposta consultada pelo próprio CLI no loopback. Não foi demonstrado um endpoint de produção que use `Value`/`RawValue` ou os mapas bool envolvidos nos registros 0649/0650/0659. O limite de corpo e as barreiras observadas reduzem exposição, mas não são prova geral de ausência de falha. [Limite e parse tipado de app grants](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants.rs#L582-L595) · [Gate e tipo da requisição](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants.rs#L789-L823) · [Limite e tipo de bandwidth](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/bandwidth_limit.rs#L30-L72) · [Parse de bandwidth](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/bandwidth_limit.rs#L164-L181)

`curve25519-dalek 4.1.3` aparece no caminho normal de criptografia, mas o RUSTSEC-2026-0620 depende do backend AVX-512 e de condições específicas de compilação/CPU. Essa parte não foi resolvida por uma análise de alvos ou configuração de build. [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html)

## rust-libp2p

### Noise / `snow`

O adaptador Noise passa frames recebidos do handshake para `snow::HandshakeState::read_message`; essa entrada vem do peer antes da autenticação. A sequência inbound propaga erros com `?` e encerra o upgrade. Não observei retry no mesmo estado depois de erro, o que restringe uma condição importante do RUSTSEC-2026-0626, mas não demonstra que o defeito de rollback do `snow 0.10.0` seja inofensivo neste adaptador. O resultado fica como caminho potencial a revisar no código corretivo e em interoperabilidade controlada. [Decoder Noise](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/io/framed.rs#L122-L143) · [Upgrade inbound](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/lib.rs#L187-L201) · [RUSTSEC-2026-0626](https://rustsec.org/advisories/RUSTSEC-2026-0626.html)

### QUIC, Rustls e RUSTSEC-2026-0349

Este é o caminho de maior atenção encontrado nesta rodada. `libp2p-tls` habilita `prefer-post-quantum`, escolhe o provider AWS-LC e tem teste que espera `X25519MLKEM768` como primeiro grupo. O QUIC cria um `QuicClientConfig` uma vez e o guarda em `Arc`; configurações de cliente derivadas são clonadas para discagem. As conexões QUIC usam o nome fixo `"l"`, embora apontem a endereços diferentes. `make_client_config` não substitui o armazenamento de retomada do Rustls; no Rustls 0.23.45, o padrão é cache de sessões em memória. Isso reúne preferência híbrida, armazenamento ativo, reutilização da configuração e o mesmo nome por destino — precondições relevantes para o RUSTSEC-2026-0349.

Assim, um `ServerHello` não autenticado que selecione X25519 pode, em princípio, contaminar a previsão associada ao nome comum; numa conexão posterior, a negociação pode ficar apenas em X25519 se o servidor legítimo aceitar esse grupo em vez de responder com `HelloRetryRequest`. A condição de política do servidor não foi verificada. O advisory descreve perda de confidencialidade pós-quântica para conexões afetadas, sem quebra de autenticação ou comprometimento de chave; a exposição do Ideal Mesh não pode ser afirmada, pois ele ainda não integrou esse candidato. Classifico como **caminho potencialmente alcançável no candidato, impacto condicionado ao comportamento do peer**, e não como exploração confirmada. [Feature e construtor TLS](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/Cargo.toml#L20-L35) · [Configuração cliente e ausência de override de resumption](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/src/lib.rs#L42-L68) · [Teste da preferência híbrida](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/src/lib.rs#L99-L111) · [Configuração QUIC compartilhada](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/quic/src/config.rs#L65-L84) · [Configuração Quinn derivada](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/quic/src/config.rs#L128-L166) · [Clonagem e nome fixo](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/quic/src/transport.rs#L296-L307) · [Cache padrão no Rustls 0.23.45](https://github.com/rustls/rustls/blob/v/0.23.45/rustls/src/client/builder.rs#L165-L177) · [RUSTSEC-2026-0349](https://rustsec.org/advisories/RUSTSEC-2026-0349.html)

O TLS libp2p usa verificador próprio que exige certificado único, autoassinado e com extensão de identidade libp2p; não segue o caminho usual de cadeia pública WebPKI ao qual se refere o advisory de raiz emSign. Não foi localizada configuração ECH nem feature Brotli nesse crate. A configuração usa o cache embutido do Rustls, cujo `Debug` é redigido; não foi localizado `ClientSessionStore` customizado que formate valores de sessão com `Debug`, condição do RUSTSEC-2026-0346. Assim, as condições específicas dos RUSTSEC-2026-0381/0382 e 0346/0347/0348 não foram demonstradas neste caminho. Essas conclusões são restritas aos manifests e trechos examinados. [Verificador libp2p](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/src/verifier.rs#L49-L83) · [Manifest TLS](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/Cargo.toml#L18-L34) · [RUSTSEC-2026-0346](https://rustsec.org/advisories/RUSTSEC-2026-0346.html) · [RUSTSEC-2026-0347](https://rustsec.org/advisories/RUSTSEC-2026-0347.html) · [RUSTSEC-2026-0348](https://rustsec.org/advisories/RUSTSEC-2026-0348.html)

`quinn-udp 0.5.15` continua relevante apenas para os alvos indicados no RUSTSEC-2026-0538 (Apple sem `fast-apple-datapath`, OpenBSD, NetBSD, Solaris e illumos). Os alvos de distribuição do Ideal Mesh ainda não estão definidos. [RUSTSEC-2026-0538](https://rustsec.org/advisories/RUSTSEC-2026-0538.html)

## Resultado e próximos passos

- A correspondência mais forte de uma chamada com as precondições do advisory é Rustls 0349 no cliente QUIC do rust-libp2p. A decisão final depende da negociação e do comportamento real dos peers.
- O RUSTSEC-2026-0626 do `snow` continua requerendo revisão do rollback no caminho de handshake; o encerramento ao primeiro erro não basta para descartá-lo.
- Os caminhos analisados de Negentropy, Zstd e JSON reduziram algumas hipóteses, sem limpar os advisories no nível de dependência.
- Ainda faltam revisão completa de entradas e features, análise dos patches upstream, inventário de licenças, definição de alvos, validação de interoperabilidade e revisão humana de segurança.

A matriz permanece N/D; nenhum candidato foi escolhido ou integrado. A00 continua pendente. Esta revisão não recomenda atualização automática nem modifica snapshots, arquitetura ou dependências do Ideal Mesh.

## Referências da rodada

- [A00 P0 — commits e contexto dos candidatos](A00-P0-STATIC-REVIEW-2026-12-11.md)
- [A00 P1 — triagem dos lockfiles no OSV](A00-P1-OSV-TRIAGE-2026-12-11.md)
- [RUSTSEC-2026-0349 — Rustls](https://rustsec.org/advisories/RUSTSEC-2026-0349.html)
- [OSV Query API](https://google.github.io/osv.dev/post-v1-querybatch/)
