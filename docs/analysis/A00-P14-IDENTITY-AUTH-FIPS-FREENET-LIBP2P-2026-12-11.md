# A00 P14 — identidade, autenticação e bootstrap: FIPS, Freenet e rust-libp2p

Data: 11/12/2026
Estado: revisão estática complementar; sem build, teste, rede, exploração ou integração.

## Fontes e método

- FIPS v0.5.3 — commit f4a5b4a8e61e340e6be7551608109a5c399f8353.
- Freenet core v0.2.176 — commit b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac.
- rust-libp2p v0.57.1 — commit 2fed78f074af91e0c7440eedd08b8f898ad4a3fe.

Os três checkouts estavam limpos e nos SHAs fixados em P0. A revisão seguiu identidade, handshake, decisão de peer e persistência em código-fonte. As conclusões descrevem somente caminhos consultados; não são auditoria criptográfica nem prova de comportamento em runtime.

## Evidências por candidato

### FIPS

A identidade de nó é secp256k1/Nostr. O Noise IK do FMP protege o handshake e vincula o peer à chave estática: o iniciador conhece a chave do respondedor, e o respondedor aprende a chave do iniciador dentro da mensagem protegida. O handler associa a identidade autenticada ao peer depois de processar a mensagem. [Construção IK](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/handshake.rs#L184-L224), [leitura da chave estática](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/handshake.rs#L457-L515), [identidade no handler](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L760-L839).

Existe ACL de peer e a autorização ocorre após a descoberta criptográfica da identidade. Peer não listado recebe decisão padrão allow; autenticação da chave não significa rede privada ou lista fechada. [ACL](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L362-L382), [gate no handshake](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L1278-L1295).

A identidade pode vir de segredo configurado, arquivo persistente, geração persistida ou modo efêmero. O modo efêmero é o padrão; continuidade do Peer ID exige persistência e proteção do segredo. Recuperação, rotação e revogação integradas não foram demonstradas. [Resolução da identidade](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L793-L950).

### Freenet

A chave X25519 de transporte também identifica o peer. No QUIC, TLS 1.3 usa assinatura XEdDSA com essa chave; conexões a peers conhecidos são fixadas à chave esperada. O ingresso de gateway sem chave previamente conhecida aceita a chave que o cliente apresenta e prova possuir. Isso prova posse da chave, mas não o papel ou a identidade externa do operador. [Modelo TLS e limite do cliente não nomeado](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/quic/identity.rs#L1-L40), [permissão por endereço e chave esperada](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/quic.rs#L1008-L1098), [ingresso gateway](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/quic.rs#L1190-L1245).

A chave provada é associada à conexão pelo protocolo P2P. A política de quem pode operar um serviço ou exercer capacidades de aplicação não foi rastreada. No ingresso nativo de gateway, a prova autocertificada não autentica a origem do cadastro/bootstrap quando não há chave esperada. [Vínculo de identidade da conexão](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/network_bridge/p2p_protoc/identity.rs#L46-L70).

Com diretório de segredos, o processo gera e persiste ou reutiliza a chave de transporte; sem esse contexto, o caminho consultado cria chave efêmera. O arquivo salvo contém chave privada em hexadecimal e define modo 0600 em Unix. ACL do Windows e proteção por keystore do sistema operacional não foram demonstradas. Rotação, revogação e recuperação continuam N/D. [Carregamento e geração](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config/secret.rs#L158-L185), [serialização do segredo](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/crypto.rs#L39-L98).

### rust-libp2p

Peer ID deriva da chave pública. O builder gera uma identidade Ed25519 nova ou aceita uma chave existente. Noise XX cifra a sessão e a identidade assina a chave estática Noise; o handshake verifica a assinatura e devolve o Peer ID. O Swarm rejeita Peer ID divergente do destino esperado em conexão de saída. TLS autentica certificados de cliente e vincula certificado a chave/Peer ID; sua configuração de cliente recebe Peer ID esperado opcional, e o Swarm também compara o destino. [Builder](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/src/builder/phase/identity.rs#L9-L22), [assinatura Noise](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/protocol.rs#L86-L102), [validação Noise](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/io/handshake.rs#L100-L118), [TLS](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/src/verifier.rs#L108-L129), [checagem do Swarm](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/swarm/src/connection/pool.rs#L700-L722).

Comportamentos e aplicação decidem autorização, papéis e acesso a serviços. O recurso plaintext é compilável no conjunto full, mas seu handshake troca chave pública/Peer ID sem assinatura e sem cifrar o canal. O crate o descreve como inseguro e para testes. Deve ser excluído do perfil privado de produção do Ideal Mesh. [Recurso full](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L14-L47), [aviso plaintext](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/plaintext/src/lib.rs#L45-L55), [troca plaintext](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/plaintext/src/handshake.rs#L35-L64).

O builder não persiste a identidade gerada. A biblioteca permite codificar e decodificar a chave privada, mas diretório, proteção local, backup e rotação ficam para o chamador. Revogação e recuperação como política de produto não foram demonstradas. [Geração](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/identity/src/keypair.rs#L95-L110), [codificação privada](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/identity/src/keypair.rs#L215-L275).

## Relação com os requisitos Ideal Mesh

- **Autenticação criptográfica do peer:** evidência estática nos perfis seguros dos três candidatos. Isso não atesta runtime, interoperabilidade nem revisão independente.
- **Canal privado sem fallback silencioso:** FIPS Noise IK, Freenet QUIC/TLS e libp2p Noise/TLS oferecem caminhos criptografados. O perfil libp2p precisa excluir plaintext; os adaptadores Ideal Mesh devem tornar a escolha fail-closed.
- **Autorização e identidade de serviço:** FIPS oferece ACL de peer aberta por padrão; Freenet liga transporte à chave comprovada, sem evidência aqui de política por capacidade/serviço; libp2p entrega identidade ao Swarm/comportamento. Nenhum demonstrou sozinho identidade Mesh Names, expiração/seqüência de registros e política de capacidades do Ideal Mesh.
- **Persistência, rotação, recuperação e revogação:** há geração e algum mecanismo de persistência, em modelos diferentes. O ciclo exigido continua incompleto ou delegado à integração.
- **Bootstrap sem serviço obrigatório:** peers conhecidos podem ser fixados a uma chave, mas autenticidade do operador/bootstrap independente e resistência operacional a eclipse/Sybil não foram avaliadas. N/D.
- **E2EE por relays, IPC local autenticado, autorização por operação e separação de chaves de rede/conteúdo/financeiras:** sem evidência suficiente nesta rodada. N/D.

## Encaminhamento

FIPS oferece identidade integrada a roteamento e ACL de peer; Freenet liga identidade de transporte ao QUIC e tem ingresso gateway autocertificado; rust-libp2p fornece blocos modulares e delega persistência e autorização de aplicação ao consumidor. Essas funções não são intercambiáveis por si só.

Para qualquer protótipo futuro, especificar a política de ingresso e identidade de serviço separadamente da prova de posse da chave de transporte, e declarar um perfil seguro do libp2p sem plaintext. Isso não aprova candidato nem autoriza integração.

Nenhuma nota foi atribuída. A matriz segue N/D e o gate A00 continua pendente.

## Limites

P14 é leitura estática de caminhos selecionados nos três SHAs. Não executa build, teste, benchmark, análise dinâmica, rede, testes de replay/downgrade, interoperabilidade ou revisão criptográfica independente. Segredos e ACLs foram examinados somente nos trechos citados.