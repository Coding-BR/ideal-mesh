# A00 P40 — caminhos de criptografia Noise e QUIC no rust-libp2p

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: dar sequência ao mapa P39 e confirmar, no código fixado, onde Noise e QUIC constroem suas sessões e selecionam provedores criptográficos; registrar a configuração de log de segredos TLS como uma questão de ambiente.

Escopo: leitura estática do checkout `libp2p/rust-libp2p` no commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`, perfil P25 `--no-default-features --features noise,quic`, alvo `x86_64-unknown-linux-gnu`, mais o código do crate `rustls 0.23.45` do registry local. Foram lidos os manifests e os pontos de construção de sessão/configuração. Nenhum comando do candidato, build, teste, handshake, binário ou conexão de rede foi executado.

Aceite: registrar os caminhos e condicionais que a fonte comprova, separar presença/configuração de uso observado em runtime, identificar riscos de configuração sem classificá-los como vulnerabilidades e preservar o gate A00 pendente.

## Caminhos confirmados

| Rota | Evidência estática | Limite da conclusão |
|---|---|---|
| Noise — alvo nativo | `transports/noise/Cargo.toml:27-32` seleciona `snow/ring-resolver` fora de WASM. `protocol.rs:42-50` cria `snow::Builder` com o `Resolver`; `protocol.rs:171-207` fornece RNG via `rand::StdRng`, DH Curve25519 via `Keypair` e delega hash/cipher a `RingResolver`. `lib.rs:128-157` constrói o estado iniciador/responder, depois mantido como `snow::HandshakeState` em `io/handshake.rs:50-80`. | Confirma a rota declarada no código para o alvo nativo. Não prova quais algoritmos, símbolos nativos ou rotinas são usados numa sessão executada. |
| Noise — WASM | O manifest seleciona `default-resolver` e `default-resolver-crypto`; os ramos `target_arch = "wasm32"` em `protocol.rs:183-207` delegam hash/cipher ao `DefaultResolver`. | O perfil P25 é Linux nativo; esta é uma condição de compilação lida, não um perfil WASM auditado nesta rodada. |
| QUIC — TLS | `transports/quic/src/config.rs:79-89` converte as configurações de `libp2p_tls::make_client_config` e `make_server_config` em configurações Quinn. `transports/tls/src/lib.rs:42-90` cria `rustls::crypto::aws_lc_rs::default_provider()` em cliente e servidor, substitui a lista de cipher suites, define versões de protocolo e verificadores/resolvedores de certificado libp2p, ALPN `libp2p` e `KeyLogFile`. `quic/src/config.rs:157-165` passa TLS a `ServerConfig::with_crypto` e `ClientConfig::new`. | Confirma a seleção/configuração AWS-LC em fonte; não revela a negociação efetiva, os grupos de chave usados ou a correção dos verificadores. A feature `prefer-post-quantum` do manifest também não comprova uma negociação pós-quântica. |
| QUIC — endpoints e Ring | `transports/quic/src/transport.rs:106-117,220-232` cria o endpoint e o listener com configuração de servidor; `transport.rs:297-306` usa `connect_with` no caminho de saída. O manifest de QUIC ativa `quinn-proto/ring`; `config.rs:170` usa explicitamente `ring::hmac::Key` com `HMAC_SHA256` para a chave de stateless reset derivada da identidade. | Confirma feature e chamada visível de HMAC Ring. Não significa que toda a proteção de pacotes QUIC use Ring: a configuração TLS deste perfil é fornecida a Quinn pelo rustls com AWS-LC. O uso de símbolos e a execução continuam sem observação. |

## Segredos TLS e ambiente

Os dois construtores em `transports/tls/src/lib.rs:65,90` instanciam `rustls::KeyLogFile::new()`. No código do crate Rustls 0.23.45 (`src/key_log_file.rs:25-36,79-103`), o construtor lê `SSLKEYLOGFILE`; quando a variável não está definida, não mantém arquivo. Quando definida, tenta abrir o caminho para anexar/criar e a implementação de `KeyLog` grava os segredos que Rustls entrega. Em Unix, define modo `0600` na criação de arquivo; isso não altera permissões de arquivo que já existe. A configuração de ACL do caminho em Windows não foi revisada.

Isto é um ponto de configuração sensível, não uma vulnerabilidade confirmada: não observamos o ambiente de nenhum processo nem executamos handshake. Como a especificação Ideal Mesh exige que segredos não apareçam em logs, uma integração futura precisa definir e verificar a política de herança/uso de `SSLKEYLOGFILE`, inclusive arquivo preexistente e ACL por plataforma, antes de aceitar este perfil para uso real. O construtor abre o caminho ao criar a configuração, portanto a variável deve ser avaliada no contexto da inicialização do consumidor.

## Escopo, interfaces e riscos

- Objetivo limitado ao rastreamento dos caminhos de entrada e configuração dos provedores no perfil P25 e ao registro do risco condicionado por `SSLKEYLOGFILE`.
- Nenhum arquivo de código, manifest, API, configuração Ideal Mesh ou interface foi alterado; nenhuma fronteira de confiança foi aprovada.
- Risco para follow-up: exportação local de segredos de sessão se o processo herdar `SSLKEYLOGFILE`; permissões efetivas variam com existência prévia do arquivo e plataforma.
- Permanecem sem revisão: contratos dos wrappers FFI/`unsafe`, ABI e símbolos vinculados, grupos/ciphers negociados, política do key log em execução e testes negativos de TLS/QUIC.

## Limites e decisão

P40 complementa P39 com os chamadores/configurações de Noise e QUIC e transforma a lista anterior de follow-ups em caminhos localizados. Não conclui segurança dos provedores, não atribui nota, não escolhe dependência e não aprova adoção. A matriz permanece N/D e o gate A00 permanece PENDENTE. Não houve mudança de arquitetura ou interfaces; snapshots, ADRs e atlas foram mantidos.
