# Ficha A00 — Iroh

**Estado:** parcial; auditoria, revisão humana e gate A00 pendentes. Nenhuma nota ou decisão de adoção.

## Identificação e escopo

- **Projeto / papel:** [Iroh](https://github.com/n0-computer/iroh), biblioteca Rust para endpoints identificados por chave pública, conectividade QUIC, hole punching e relays. Papel possível: camada de conectividade/transferência; não é por si só um daemon IP/TUN, política de acesso ou solução completa de malha para o Ideal Mesh.
- **Release / commit auditado:** `v1.6.0`, `9432590936f1bb9b7ad6d3933d5584c0da1478fd`; metadados e revisões estáticas em 11/12/2026.
- **Mantenedores:** política de manutenção, resposta a vulnerabilidades e cobertura de suporte não foram avaliadas nesta ficha.
- **Toolchain/perfil:** os manifests consultados usam edition 2024 e MSRV 1.91 para `iroh`. Não há perfil de produção Ideal Mesh escolhido nem build desta revisão.

## Licença e dependências

- Os pacotes do workspace consultados declaram `MIT OR Apache-2.0`. O inventário P9 encontrou `LICENSE-BSD3` nos crates `iroh` e `iroh-relay`; os arquivos MIT/Apache da raiz não aparecem nas listas desses pacotes. P161 conferiu o conteúdo: o aviso de `iroh` aponta `src/socket**` como partes derivadas de Tailscale e apresenta condições BSD3; o aviso de `iroh-relay` também registra derivação de Tailscale, sem apontar arquivos específicos. A reconciliação de headers e notices na distribuição completa permanece pendente; isso não conclui violação nem é parecer jurídico. [P161](../analysis/A00-P161-VEILID-ERROR-PROPAGATION-IROH-NOTICES-2026-12-12.md).
- P10 encontrou `rustls 0.23.46` no lockfile consultado e relacionou a versão à correção examinada em P3. Isso não substitui inventário completo de CVEs, features, alvos, licenças transitivas ou SBOM do perfil de produção.

## Arquitetura, interfaces e confiança

- `EndpointId` é derivado da chave pública Ed25519. O handshake QUIC/TLS autentica o ID do peer; a própria biblioteca deixa à aplicação decidir se aceita esse peer. Autenticação não é autorização de serviço.
- `Endpoint::bind` gera nova chave quando nenhuma é fornecida. Para manter identidade entre reinícios, o consumidor precisa armazenar e reapresentar a chave. A chave secreta usa `ZeroizeOnDrop` e seu `Debug` é redigido; armazenamento, backup, recuperação, rotação e ACL do arquivo/serviço consumidor não foram revisados.
- Hole punching e relay são parte do papel de conectividade; P10 aponta que relays podem ser operados pelos usuários. Descoberta, bootstrap, configuração e dependência operacional foram apenas triados, sem teste de conectividade ou análise completa de requisitos.
- A biblioteca não fornece a política local do Ideal Mesh para peers, IPC/control plane, grants por serviço ou gerenciamento do daemon. Telemetria, atualização do aplicativo consumidor, `unsafe`/FFI e limites de recursos continuam sem revisão dedicada.

## Requisitos Ideal Mesh

- Evidência parcial de endpoint com chave pública e transporte autenticado.
- O ciclo de identidade estável depende integralmente do integrador; ACL e autorização de aplicações não vêm resolvidas pela autenticação do endpoint.
- Não foi demonstrado roteamento IP/TUN, interoperabilidade com FIPS/libp2p/Reticulum, funcionamento sem WAN, independência de serviço externo ou adequação ao perfil Edge.
- Relays e discovery precisam ser avaliados para configuração controlada e para o requisito de não obrigar servidor central. Nenhum resultado de rede foi medido.

## Verificações, riscos e decisão

- P9/P10/P11/P161 registram triagem de papéis, manifests, identidade, persistência de chaves e conteúdo de amostras de pacotes/avisos BSD. Não houve build, teste, benchmark, interoperabilidade, inspeção de deployment ou validação do pacote distribuído nesta ficha.
- Riscos pendentes: persistência e autorização no integrador; configuração e disponibilidade de relay/descoberta; notices/licenças de distribuição; grafo completo de dependências/features; `unsafe`/FFI; limites de recursos e suporte de plataformas.
- Testes, benchmarks, SBOM completo, nota por critério e revisão humana: **N/D / pendentes**.
- **Decisão:** manter como candidato P0 de conectividade para comparação; nenhuma dependência ou código aprovado para adoção.

## Fontes fixadas

- [Triagem de Iroh/Veilid — P10](../analysis/A00-P10-IROH-VEILID-STATIC-INTAKE-2026-12-11.md)
- [Identidade e persistência — P11](../analysis/A00-P11-IDENTITY-KEYS-REVIEW-2026-12-11.md)
- [Inventário de arquivos de licença em pacotes — P9](../analysis/A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md)
- [Manifesto `iroh` no commit fixado](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/Cargo.toml)
- [Bind e chave de identidade no commit fixado](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/src/endpoint.rs)
- [P13 — requisitos de identidade/autenticação](../analysis/A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md)
