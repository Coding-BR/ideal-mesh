# A00 P16 — identidade de serviço e autorização em FIPS, Freenet e rust-libp2p

Data: 11/12/2026
Estado: leitura estática complementar; sem seleção ou integração.

## Escopo e método

Comparar os limites de identidade de serviço e concessões de acesso nos mesmos commits usados em P0/P14:

- FIPS v0.5.3 — `f4a5b4a8e61e340e6be7551608109a5c399f8353`.
- Freenet core v0.2.176 — `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- rust-libp2p v0.57.1 — `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.

Foram lidos os caminhos de alias/ACL do FIPS, concessões nativas/API do Freenet e o comportamento genérico request-response do libp2p. Também foram lidos testes relacionados nos fontes do FIPS e Freenet. Não houve execução de teste ou build.

A referência normativa é o ADR-0002: identidade autocertificante de serviço como referência canônica, aliases locais e registros assinados, e publicação somente de serviço explicitamente autorizado. `SECURITY.md` exige mínimo privilégio e identidade verificável nas conexões privadas. Nenhum desses requisitos foi alterado nesta análise.

## Evidência por candidato

### FIPS

O `HostMap` é uma tabela local de nome legível para npub, alimentada por aliases da configuração de peers e por arquivo administrado pelo operador. A ACL aceita npub ou alias, resolve o alias para `PeerIdentity` e avalia a decisão sobre o peer. Sem regras aplicáveis, o resultado é `DefaultAllow`. Isso é controle de ingresso de peers no nó; os caminhos lidos não apresentam registro assinado de serviço, autorização por serviço ou permissões por operação. [Descrição e fontes do HostMap](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/hosts.rs#L1-L10), [resolução de alias](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L474-L484), [decisão da ACL](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L336-L378).

Os testes do upstream cobrem resolução case-insensitive, deduplicação de alias e npub, e rebasing que muda qual peer um alias permite. Eles verificam a semântica da ACL local, não um registro global ou assinado de serviço. [Testes de alias da ACL](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L1316-L1349), [teste de rebasing](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L1675-L1714).

### Freenet

P14 acompanhou identidade da conexão P2P, mas não percorreu todo o fluxo de grants da API. Neste commit há concessões nativas de aplicação: um cliente nativo solicita acesso para um ID de contrato; o usuário aprova em página servida pelo nó; o cliente recebe um token durável. O registro liga o hash do token a `AppIdentity::WebApp(contract_id)`; ao usar o token, o nó recupera o contrato e trata a conexão como a aplicação web correspondente, incluindo sua origem de mensagem para delegates. Portanto, existe autorização real por aplicação neste escopo. [Fluxo e escopo descritos pelo módulo](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants.rs#L1-L26), [resolução do token para a aplicação](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants.rs#L359-L401), [persistência do grant associada ao contrato](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants.rs#L887-L914), [identidade/origem aplicada ao WebSocket](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/client_events/websocket.rs#L1551-L1584).

O token é armazenado como hash. O usuário pode revogar o grant; o fluxo remove o registro e cancela conexões já abertas. As rotas e o uso do grant são restritos a conexões locais, `Host` loopback, sem headers de encaminhamento e fora do hosted mode. Isso torna o recurso um precedente de autorização local, durável e ligada a uma aplicação, não uma credencial geral de serviço na malha. O `user_context`/token do hosted mode é um contexto per-user separado, carregado na conexão; não deve ser confundido com o app grant. [Gates e revogação declarados](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants.rs#L61-L105), [cancelamento e remoção na revogação](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants.rs#L431-L478), [contextos separados na conexão](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server.rs#L78-L107).

Os testes existentes cobrem aprovação e emissão, armazenamento somente do hash, limites loopback/hosted e encaminhamento, expiração e revogação de conexões ativas. Foram inspecionados, não executados. [Emissão e resolução](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants/tests.rs#L169-L208), [restrições de acesso](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants/tests.rs#L440-L501), [revogação durante conexão](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server/client_api/app_grants/tests.rs#L1281-L1308).

Os caminhos examinados não demonstram uma identidade Ideal Mesh de serviço com nome assinado e resolução na malha, uma política de capacidades por operação interoperável ou portabilidade desse grant para além da API local do Freenet. Esses pontos continuam N/D.

### rust-libp2p

O comportamento `request-response` é genérico: quem integra fornece codec, tipos de mensagem e protocolos suportados. O envio nomeia um `PeerId`; o evento recebido devolve o `PeerId`, conexão e mensagem. O crate fornece a identidade de transporte e o canal de mensagens, mas não define identidade de serviço, papéis ou autorização de aplicação. Essas decisões ficam no comportamento/código consumidor do Ideal Mesh. [Contrato genérico](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/request-response/src/lib.rs#L19-L39), [protocolos configuráveis e envio para PeerId](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/request-response/src/lib.rs#L353-L445), [PeerId nos eventos recebidos](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/request-response/src/lib.rs#L119-L130).

## Síntese para os requisitos Ideal Mesh

| Candidato | Evidência útil | Limite para identidade/autorização Ideal Mesh |
|---|---|---|
| FIPS | Alias local para chave de peer e ACL de ingresso do peer | Não é identidade assinada de serviço nem política por aplicação/operação |
| Freenet | Grant de usuário para uma aplicação/contrato, persistente e revogável | Credencial fica no escopo da API local do Freenet; não prova nomes de serviço assinados ou política interoperável na malha |
| rust-libp2p | PeerId autenticado entregue a comportamento request-response configurável | O chamador precisa implementar identidade de serviço, autorização e ciclo de grants |

P16 complementa a frase limitada de P14 sobre política de serviço: o grant Freenet não havia sido rastreado naquele escopo. A evidência nova melhora a descrição de capacidades do candidato, sem mudar a conclusão comparativa. Para o Ideal Mesh, identidade de serviço, registros assinados/resolução, autorização explícita por operação, revogação portátil e sua integração com a identidade de transporte permanecem N/D.

Nenhuma nota foi atribuída. Nenhum candidato foi pontuado, aprovado ou integrado. O gate A00 continua pendente.

## Impacto, verificações e reversão

Somente documentação e índices A00. Sem mudança de requisito, código, dependência, API ou arquitetura; snapshots ficam inalterados. Foi feita leitura estática dos trechos e testes citados nos SHAs registrados. Builds, testes automatizados, rede, benchmarks, interoperabilidade e revisão humana não foram executados.

Reverter o registro e suas entradas de índice remove apenas evidência documental; não altera software nem confiança em peers.
