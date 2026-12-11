# A00 P0 — revisão estática dos commits de release

Data: 11/12/2026
Estado: triagem de código parcial; gate A00 pendente; nenhum candidato aprovado.

## Objetivo, escopo e aceite

Relacionar evidência de arquitetura, identidade, superfície local, dependências, atualização e licença aos requisitos de v0.9 antes de pontuar os candidatos. A leitura foi feita nos commits exatos das últimas releases identificadas pela API oficial do GitHub:

| Projeto | Release revisada | Commit auditado |
|---|---|---|
| FIPS | v0.5.3, publicada em 16/10/2026 | `f4a5b4a8e61e340e6be7551608109a5c399f8353` |
| Freenet core | v0.2.176, publicada em 10/12/2026 | `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` |
| rust-libp2p | v0.57.1, publicada em 15/10/2026 | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` |

Responsáveis observados nas fontes fixadas: FIPS cita Johnathan Corgan como autor/mantenedor do pacote; o README de rust-libp2p lista Elena Frank e João Oliveira; os arquivos lidos do Freenet não identificaram uma lista de mantenedores. Mapear o processo e responsáveis de segurança do Freenet continua pendente.

Foram lidos manifests, políticas e trechos selecionados de código/documentação em clones temporários somente para leitura, fora deste repositório. Nenhum código upstream foi adicionado ao workspace, compilado ou executado; nenhum script upstream foi executado. Esta revisão não é auditoria completa.

## Riscos e limites desta rodada

- Não houve varredura de licenças arquivo a arquivo, SBOM, análise de CVEs, build, testes, fuzzing, interoperabilidade, benchmark ou teste em hardware.
- Documentação upstream foi tratada como declaração do projeto, não como verificação independente. Não foi feita revisão criptográfica nem análise linha a linha de todos os caminhos de entrada.
- As liberações estão fixadas por commit. O conteúdo de branches móveis não é a base desta análise.
- A licença do Ideal Mesh continua indefinida; isso precisa ser resolvido antes de aceitar contribuições ou código externo.

## Ficha parcial — FIPS

**Papel observado:** sistema de malha com roteamento, transportes heterogêneos, túnel IPv6/TUN e API de datagramas por chave. Inclui também gateway LAN e componentes de controle/empacotamento, portanto sua superfície é maior que uma biblioteca de transporte. O README upstream declara que o protocolo e as APIs ainda não são estáveis; a política de segurança declara que não houve auditoria criptográfica independente.

**Identidade e superfície local:** a identidade usa secp256k1 compatível com Nostr. A configuração aceita `nsec` e o caminho de persistência escreve a chave como texto em arquivo; no Unix o código tenta impor `0600` e `O_NOFOLLOW`, enquanto documenta que no Windows a ACL é herdada da pasta. A própria implementação de `Identity` deriva `Clone` e comenta que apagar os valores sob controle do crate não apaga todas as cópias intermediárias da pilha. O socket de controle vem habilitado por padrão e confia em permissões do filesystem ou bind em loopback; a API nativa, que permite ao processo local agir como a identidade do nó e receber tráfego, vem desabilitada por padrão. Esses limites precisam ser examinados no fluxo completo de inicialização, permissões e comandos antes de qualquer adaptação.

**Conectividade e dependências:** o projeto descreve peering manual, descoberta local via mDNS e descoberta/NAT opcionais mediadas por relays Nostr. O manifest inclui, entre outras, secp256k1, Noise/crypto, Nostr SDK, Tokio, transportes e dependências específicas de SO para TUN, netlink e firewall. Não foi levantada a árvore transitiva nem verificada a licença de cada crate. A presença de TUN, gateway, regras de firewall e serviços de SO exigiria avaliação de privilégio e isolamento própria; nenhuma ação de rede foi executada.

**Compatibilidade com Ideal Mesh:** é o candidato mais próximo da camada de malha IP descrita no projeto, mas essa proximidade vem com API instável, integração de sistema operacional e pontos de gestão de segredo já identificados na leitura estática. A afirmação de tráfego autenticado/criptografado do README não substitui auditoria nem teste negativo.

## Ficha parcial — Freenet core

**Papel observado:** nó P2P para serviços e estado compartilhado, com contratos WASM e delegates; não é um roteador de camada IP. O workspace contém o binário `freenet`, ferramenta de desenvolvimento e vários crates e testes de integração.

**Runtime e operações:** o manifest do core declara Rust 1.95 e, por padrão, habilita `redb`, `trace`, `websocket` e `wasmtime-backend`. `trace-ot` é feature separada. O projeto executa contratos WASM recebidos de terceiros em Wasmtime e mantém código de limites/interrupção por epoch; a leitura desta rodada não verificou a efetividade desses limites sob ataque. Para builds limpos, a verificação/atualização automática fica ligada por padrão e consulta o redirecionamento de releases do GitHub; há opção explícita `--disable-auto-update`. O manifest documenta ainda dependência exata de um fork temporário `freenet-quinn`/`freenet-quinn-proto`, justificada pelo projeto por um ajuste de encerramento de panic em QUIC. Isso amplia a revisão necessária de atualização, proveniência e manutenção.

**Licença:** o core usa `LICENSE.md` com GNU AGPL versão 3. O texto upstream distingue o uso de `freenet-stdlib` sob LGPL e o acesso por protocolo de rede sem link direto ao core. Isso registra a posição dos autores; não é conclusão jurídica para a arquitetura do Ideal Mesh. A forma pretendida de distribuição e execução precisa de revisão antes de qualquer adoção.

**Compatibilidade com Ideal Mesh:** pode ser avaliado separadamente como substrato de aplicações/serviços distribuídos. Não deve receber nota como concorrente direto de uma biblioteca de transporte ou de uma malha IP. A atualização por GitHub é desativável, mas o comportamento padrão, a política de update e o limite entre nó, contratos e delegates precisam de análise de privacidade e confiança.

## Ficha parcial — rust-libp2p

**Papel observado:** framework modular de transporte, multiplexação, `Swarm` e protocolos. O próprio README descreve uma biblioteca e uma coleção de componentes; a aplicação combina transportes, segurança, muxer e comportamentos. Não fornece sozinho daemon de malha IP, TUN, política de acesso, persistência de identidade ou configuração pronta para Ideal Mesh.

**Composição e identidade:** a facade `libp2p` expõe features opcionais. A feature `full` habilita, entre outros módulos, `plaintext`; o crate de plaintext documenta sua configuração como handshake inseguro para testes. Isso não ativa automaticamente plaintext numa aplicação, mas exige seleção deliberada de features e configuração segura. O builder `with_new_identity()` gera uma identidade Ed25519 nova; uma identidade estável requer que o aplicativo carregue e passe uma chave persistida por `with_existing_identity()`, protegendo esse arquivo/armazenamento. A documentação do Noise diz que o padrão XX é o garantido para interoperabilidade entre implementações libp2p.

**Limites e licença:** a feature-gating permite compor Kademlia, AutoNAT, relay, mDNS, QUIC/TCP e limites de conexão, mas a política efetiva depende das escolhas da aplicação; não foi verificada a configuração padrão de cada protocolo. O crate facade e os pacotes centrais examinados declaram MIT; o workspace declara Rust 1.88. Isso não substitui varredura de licenças e avisos de todos os pacotes transitivos. Uma busca estática encontrou bindings `extern "C"` nos transportes WebSys para navegador; não foi feita revisão completa de `unsafe` no workspace.

**Compatibilidade com Ideal Mesh:** bom baseline para comparar um motor de transporte modular, dentro do papel já definido por ADR-0005. Não preenche sozinho a camada de roteamento IP, a persistência de identidade nem as políticas de produto; esses componentes continuariam sob responsabilidade do Ideal Mesh.

## Comparação de papel — sem nota

| Questão | FIPS | Freenet core | rust-libp2p |
|---|---|---|---|
| Camada principal observada | Malha/roteamento IP e transporte | Serviços, contratos e estado distribuído | Biblioteca modular de transporte e protocolos |
| Aproximação ao transporte do Ideal Mesh | Alta, com ampla integração de SO | Indireta; foco em serviços P2P | Alta para composição de transporte, sem produto de malha IP |
| Risco já visível na leitura | Protocolo instável, sem auditoria criptográfica independente declarada; segredo e socket local exigem revisão | AGPL no core, update externo ligado por padrão, runtime de contratos e fork QUIC | Segurança depende da composição; plaintext existe para testes; identidade persistente fica no app |
| Licença no componente examinado | MIT no manifest raiz | AGPL-3 para `freenet-core` | MIT nos crates centrais examinados |
| Estado de decisão | N/D | N/D | N/D |

Não atribuo notas numéricas. Os papéis não são equivalentes e a evidência ainda não cobre requisitos eliminatórios, árvore/licença de dependências, testes negativos ou desempenho. A matriz permanece N/D e não há ADR de seleção.

## Próxima etapa e rollback

1. Completar as fichas por arquivo e obter inventário de crates, SBOM, licenças e avisos dos três commits.
2. Fazer revisão direcionada dos caminhos de entrada, autenticação, autorização, replay, gestão de chaves, bootstrap, relay, atualizações, telemetria e limites de recursos.
3. Só depois de revisar scripts e dependências, executar builds/testes em laboratório descartável com dados sintéticos, sem abrir nó público. Benchmarks e ARM64 ficam explicitamente pendentes.
4. Produzir matriz com evidência por nota, proposta de ADR e plano de reversão; solicitar revisão humana de segurança e licença antes de qualquer aprovação.

Sem mudança de arquitetura: nenhum snapshot foi alterado ou criado. Para reverter esta rodada documental, reverta o commit que adiciona este relatório e seus links/registros; nenhum checkout upstream está dentro do repositório.

## Fontes upstream fixadas

- [FIPS README](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/README.md), [SECURITY.md](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/SECURITY.md), [manifest](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml), [config de identidade e socket](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs), [persistência de chave](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs), [tipo Identity](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/identity/local.rs).
- [Freenet core manifest](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/Cargo.toml), [licença](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/LICENSE.md), [auto-updater](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/auto_update.rs), [runtime Wasmtime](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/wasm_runtime/engine/wasmtime_engine.rs).
- [rust-libp2p README](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/README.md), [manifest da facade](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml), [builder de identidade](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/src/builder/phase/identity.rs), [Noise](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/lib.rs), [plaintext](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/plaintext/src/lib.rs).
