# Ficha A00 — FIPS

**Estado:** parcial; auditoria, revisão humana e gate A00 pendentes. Nenhuma nota ou decisão de adoção.

## Identificação e escopo

- **Projeto / papel:** [FIPS](https://github.com/jmcorgan/fips), daemon e sistema de malha/roteamento IP com transportes heterogêneos, túnel IPv6/TUN, gateway LAN, control socket e API nativa. Papel potencial: fundação de rede; superfície maior que uma biblioteca de transporte.
- **Release / commit auditado:** `v0.5.3`, `f4a5b4a8e61e340e6be7551608109a5c399f8353`; revisão datada de 11/12/2026.
- **Mantenedor observado:** Johnathan Corgan, conforme fontes do release P0. Processo de resposta a incidentes precisa de confirmação.
- **Toolchain/perfil consultado:** P1 registra resolução Cargo com Rust `1.94.1`; lockfile e fontes estão fixados no commit acima. O perfil de produção e a matriz de alvos do Ideal Mesh ainda não foram escolhidos.

## Licença e dependências

- O pacote `fips-mesh 0.5.3` declara MIT; `cargo package --list --no-verify --offline --locked` lista `LICENSE` e `packaging/debian/copyright` (P9).
- Perfil Linux com features padrão: 304 pacotes, sem declaração SPDX ausente no conjunto consultado. O grafo inclui `rustables`/`rustables-macros` GPL-3.0-or-later, `tun` WTFPL, `option-ext` MPL-2.0 e `webpki-roots` CDLA-Permissive-2.0 (P5). Isso exige revisão de obrigações para a forma de distribuição pretendida; não é parecer jurídico.
- P1 consultou 448 pares crate/versão do lockfile e encontrou 15 correspondências OSV; P2 mapeou parte do alcance. P25 adiciona um snapshot CycloneDX para este perfil; a geração e cobertura continuam parciais, sem SBOM abrangente ou revisão de todos os alvos/arquivos.

## Arquitetura, interfaces e confiança

- O daemon aceita peers por peering manual e descoberta local mDNS; descoberta/NAT via relays Nostr é opcional. A implementação inclui TUN, firewall/netlink e integração com o SO. Não foi confirmado que serviços externos sejam obrigatórios para a operação completa.
- A identidade é secp256k1/Nostr. O FMP usa um handshake denominado Noise IK, com autenticação das chaves estáticas baseada nos DH; P54 registra desvio no AAD do transcript, portanto interoperabilidade e garantias do framework não devem ser presumidas. ACL aplica política depois da autenticação, mas peers não listados recebem `allow` por padrão.
- Identidade efêmera é o padrão; persistência é opt-in e `nsec` fica em texto no arquivo ou, se configurado, no YAML. P53 detalha que Unix aplica `0600` e `O_NOFOLLOW` ao gravar, mas o carregamento de arquivo existente apenas avisa modo aberto e segue symlink; o Windows protege o caminho do serviço por ACL herdada de `ProgramData`. Pacotes Unix revisados semeiam YAML padrão em `0600`, mas preservam configurações existentes; o módulo NixOS usa `root:fips 0664`, então membros do grupo podem ler `nsec` se o operador o configurar no YAML. Há limpeza explícita de algumas cópias, enquanto a documentação upstream reconhece cópias residuais em parse/construção/movimentos. Rotação, recuperação, revogação e keystore não foram demonstrados.
- O control socket vem habilitado por padrão e permite comandos mutáveis. Unix usa grupo `fips`/modo `0770`; Windows limita a loopback, sem distinguir usuários locais. A API nativa é separada e desligada por padrão, mas um processo com acesso pode agir pela identidade do nó e receber tráfego.
- Há revisão parcial dos caminhos Nostr/Negentropy, JSON e `AsyncFd` em P2. P26 não localizou verificador de release/updater nem exporter remoto no `src` do pacote; `fipsctl stats metrics` consulta contadores JSON pelo control socket. P27 leu o build script raiz (hash/estado via Git e cfgs de alvo) e triou o instalador systemd privilegiado. P28 priorizou `bindgen`/headers Linux (`rustables`), `pkg-config`/D-Bus e compilação nativa de `ring`/`secp256k1-sys`. P29 confirmou Bindgen/libclang em `rustables`, `dbus-1 >= 1.6` por pkg-config em `libdbus-sys` sem feature vendored, e C compilado por `cc` em `secp256k1-sys`; o `ring` publicado usa assembly pré-gerado. P30 registra Rust 1.94.1 e builds/CI declarados para Linux, Android, macOS e Windows; o workflow contém gate de SHA para actions, mas não consultamos resultados nem configuração real do ambiente de publicação. Restam os demais scripts transitivos, toolchains do host e revisão completa de `unsafe`, FFI e caminhos de entrada.

## Requisitos Ideal Mesh

- [P32 — scripts de build](../analysis/A00-P32-BUILD-SCRIPT-NETWORK-SCREEN-2026-12-11.md): nos 44 alvos `custom-build` do perfil, a busca não encontrou cliente HTTP/TCP nem downloader; os comandos Git do build raiz leem hash/estado local. Ferramentas chamadas e rede indireta não foram validadas.
- [P33 — subprocesso Windows de `tun`](../analysis/A00-P33-WINDOWS-BUILD-SUBPROCESS-REVIEW-2026-12-11.md): `tun 0.8.14` contém `cargo metadata` filho sem flags de lock/offline. A dependência está sob `cfg(unix)`, portanto não integra builds nativos Windows do FIPS; a interação host/alvo em cross-compilação permanece sem verificação.
- [P34 — subprocessos do perfil Linux](../analysis/A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md): nos 44 alvos, o build raiz consulta Git local; dependências sondam Rust e permitem `RUSTC_WRAPPER`. Os probes FreeBSD/Emscripten são condicionais a outros alvos; nenhum comando foi executado.
- [P35 — matriz e bancada](../analysis/A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md): o primeiro perfil proposto é Linux x86_64; CI também declara ARM64, macOS, Windows, Android e OpenWrt. Targets declarados não comprovam builds; SDKs, linkers e toolchains ainda precisam ser fixados.
- [P44 — ACL de ingresso](../analysis/A00-P44-FIPS-ACL-INGRESS-REVIEW-2026-12-11.md): default-allow documentado; `peers.allow` não é estrito sem `ALL` em `peers.deny`. ACL ilegível na inicialização resulta em snapshot vazio e retry pelo tick do rx loop. O primeiro tick pode executar imediatamente, mas dials estáticos começam dentro de `Node::start` e filas de prioridade maior podem preceder o reload. Testes `Node` cobrem decisões com reload explícito, não esse startup; runtime não executado.
- [P53 — armazenamento e ciclo de vida da chave](../analysis/A00-P53-FIPS-IDENTITY-KEY-LIFECYCLE-REVIEW-2026-12-11.md): chave em texto simples, gravação endurecida em Unix, ACL no caminho padrão Windows e limpeza parcial em memória. Os pacotes Unix semeiam YAML padrão em `0600`; NixOS permite leitura do YAML ao grupo `fips`, condicional ao operador configurar `nsec` ali. Persistência pode cair para identidade efêmera se a gravação falhar; sem reprodução dinâmica ou adoção.
- [P54 — transcript Noise](../analysis/A00-P54-FIPS-NOISE-TRANSCRIPT-BINDING-REVIEW-2026-12-11.md): o handshake mantém `h`, mas as funções `encrypt_and_hash`/`decrypt_and_hash` usam AAD vazio, divergindo da seção 5.2 do framework Noise. Há risco confirmado de incompatibilidade com peers conformes; não foi demonstrado bypass de autenticação. O hash é usado como epoch de sessão no controle local do Bloom, não como AAD ou chave.

| Critério | Evidência parcial | Lacuna |
|---|---|---|
| Transporte/IP | Malha, peers, Noise IK, tunelamento e integrações de SO | API upstream declarada instável; cobertura, interoperabilidade e desempenho sem medição |
| Identidade/autorização | Chave de peer autenticada e ACL | Default allow; política por serviço/operação e ciclo de chave exigem política complementar ou prova |
| Controle local | Socket Unix protegido por grupo; loopback no Windows | Autorização por usuário/ação incompleta; API nativa exige análise própria |
| Portabilidade | Rust e múltiplos transports/SO | Alvos, privilégios, ARM64 e Edge precisam de prova |
| Licença/manutenção | MIT no crate; maintainer identificado | Grafo Linux inclui licenças de interesse; revisar distribuição e processo de segurança |

## Verificações, riscos e decisão

- **Executado:** leituras estáticas P0/P2/P14–P16, P44, P53 e P54; OSV e árvores Cargo de metadados P1/P5; listagem de pacote P9. **Não executado:** scripts de build, build/testes upstream, testes negativos, fuzzing, rede, interoperabilidade, benchmark ou hardware.
- **Riscos prioritários:** desvio do processamento Noise por ausência de AAD com transcript; superfície privilegiada de TUN/gateway/firewall; persistência de segredo em texto, configuração NixOS legível pelo grupo e cópias residuais; ACL por SO; socket administrativo; API instável; composição de dependências/licenças. Mitigação e proprietário ainda sem definição.
- **Pontuação:** todos os critérios N/D. Requisitos eliminatórios não avaliados por completo.
- **Decisão:** pendente. É um comparador de fundação de rede, não aprovado para adaptação ou integração.
- **ADR/snapshot/rollback:** não há ADR de seleção, snapshot de build ou plano de fallback específico. P0 e relatórios relacionados são a evidência parcial: [P0](../analysis/A00-P0-STATIC-REVIEW-2026-12-11.md), [P1](../analysis/A00-P1-OSV-TRIAGE-2026-12-11.md), [P2](../analysis/A00-P2-CALLPATH-REVIEW-2026-12-11.md), [P5](../analysis/A00-P5-LICENSE-PROFILE-REVIEW-2026-12-11.md), [P9](../analysis/A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md), [P14](../analysis/A00-P14-IDENTITY-AUTH-FIPS-FREENET-LIBP2P-2026-12-11.md), [P15](../analysis/A00-P15-LOCAL-CONTROL-REVIEW-2026-12-11.md), [P16](../analysis/A00-P16-SERVICE-IDENTITY-AUTH-REVIEW-2026-12-11.md), [P25/SBOM](../analysis/A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md), [P26](../analysis/A00-P26-UPDATE-TELEMETRY-2026-12-11.md), [P27](../analysis/A00-P27-BUILD-INSTALL-SCRIPT-REVIEW-2026-12-11.md), [P28](../analysis/A00-P28-BUILD-SCRIPT-STATIC-SCREEN-2026-12-11.md), [P29](../analysis/A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md), [P30](../analysis/A00-P30-CI-WORKFLOW-REVIEW-2026-12-11.md), [P44](../analysis/A00-P44-FIPS-ACL-INGRESS-REVIEW-2026-12-11.md), [P53](../analysis/A00-P53-FIPS-IDENTITY-KEY-LIFECYCLE-REVIEW-2026-12-11.md), [P54](../analysis/A00-P54-FIPS-NOISE-TRANSCRIPT-BINDING-REVIEW-2026-12-11.md).
