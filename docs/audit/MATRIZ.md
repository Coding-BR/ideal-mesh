# Matriz de avaliação — notas N/D; triagem parcial registrada

Os arquivos selecionados por Cargo para sete crates em cinco candidatos foram conferidos em [A00-P9-PACKAGED-LICENSE-REVIEW](../analysis/A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md). A lista não cobre os pacotes transitivos ou o formato final de distribuição do Ideal Mesh.
Iroh v1.6.0 e Veilid v0.5.8 têm triagem inicial de papéis, manifests e grafo TLS em [A00-P10-IROH-VEILID-STATIC-INTAKE](../analysis/A00-P10-IROH-VEILID-STATIC-INTAKE-2026-12-11.md); ambos seguem sem nota.
Identidade, persistência e tratamento de chaves estão em [A00-P11-IDENTITY-KEYS-REVIEW](../analysis/A00-P11-IDENTITY-KEYS-REVIEW-2026-12-11.md); o relatório registra um caminho de erro do Veilid que inclui a chave secreta, sem classificar exploração ou severidade. As notas permanecem N/D.
O rastreamento de assinatura de `NodeInfo`/envelope e confiança de bootstrap do Veilid está em [A00-P12-VEILID-PEER-AUTH-BOOTSTRAP](../analysis/A00-P12-VEILID-PEER-AUTH-BOOTSTRAP-2026-12-11.md); o perfil sem chaves confiáveis aceita registros de bootstrap sem autenticar o emissor. Isso não equivale a admissão geral de RPC sem assinatura; sem nota.
O vínculo entre as evidências P11/P12 e os requisitos de `SECURITY.md`/SPEC está em [A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP](../analysis/A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md). E2EE por relays, IPC, identidade de serviço, rotação/revogação e independência de bootstrap continuam sem prova; nenhum critério ganhou nota.
A leitura P14 de FIPS/Freenet/rust-libp2p está em [A00-P14](../analysis/A00-P14-IDENTITY-AUTH-FIPS-FREENET-LIBP2P-2026-12-11.md): os perfis seguros autenticam chaves de peer, com limites distintos em política de ingresso e persistência; plaintext de libp2p não é seguro para conexões privadas. E2EE por relay, identidade de serviço e ciclo completo de chave continuam N/D.
P15 rastreia as superfícies de administração local em [A00-P15](../analysis/A00-P15-LOCAL-CONTROL-REVIEW-2026-12-11.md): FIPS aplica permissões de grupo no Unix e só loopback no Windows; Freenet usa bind loopback padrão e hosted mode tokenizado; rust-libp2p não implementa painel/API de daemon. Capacidade por operação, grants completos, revogação e IPC do Ideal Mesh continuam N/D.
P16 complementa a análise de serviço em [A00-P16](../analysis/A00-P16-SERVICE-IDENTITY-AUTH-REVIEW-2026-12-11.md): FIPS resolve alias para ACL de peer; Freenet tem grant de usuário ligado a um contrato/app, durável e revogável, restrito à API local; rust-libp2p deixa a autorização de serviço ao consumidor. Esse grant é evidência positiva para o candidato, mas não demonstra Mesh Names/serviço assinado, política interoperável por operação ou revogação portátil. Requisitos Ideal Mesh seguem N/D.
P17 revisa PKARR `v9.0.0` no commit fixado em [A00-P17](../analysis/A00-P17-PKARR-SIGNED-NAMES-REVIEW-2026-12-11.md): nome DNS/URI derivado de chave e registros assinados, com descoberta opcional de endpoints e DHT/relays configuráveis. É evidência para um subsistema de nomes/chaves; não demonstra nome humano global, autorização por operação, ciclo de recuperação/revogação de chave ou resiliência operacional. Não altera notas; continua sem adoção.
P18 verifica o metadado `MIT` e o arquivo `LICENSE` dos artefatos crates.io de `pkarr 9.0.0`/`pkarr-relay 3.0.0` em [A00-P18](../analysis/A00-P18-PKARR-LICENSE-PACKAGING-REVIEW-2026-12-11.md). Grafo de dependências, headers, assets e formatos não Rust não foram cobertos. Sem nota ou conclusão jurídica.
P19 encontra no PKARR uma feature TLS RPK opcional que verifica a chave do servidor contra endpoints obtidos de registros assinados [A00-P19](../analysis/A00-P19-PKARR-TLS-ENDPOINT-AUTH-REVIEW-2026-12-11.md). É evidência para autenticação de servidor quando usada; não é mTLS nem política de aplicação, e não demonstra rotação/revogação ou uso pelo Ideal Mesh. Sem nota.
P20 revisa o armazenamento de `Keypair` em [A00-P20](../analysis/A00-P20-PKARR-KEY-STORAGE-REVIEW-2026-12-11.md): segredo hexadecimal, modo Unix definido depois da gravação e sem política ACL Windows no helper; o `zeroize` efetivo permanece por confirmar. Não demonstra proteção, ciclo de vida ou separação de chaves conforme Ideal Mesh. Sem nota.
P21 confere a árvore de features do pacote PKARR `full` em [A00-P21](../analysis/A00-P21-PKARR-ZEROIZE-FEATURE-REVIEW-2026-12-11.md): `ed25519-dalek 3.0.0` aparece sem `zeroize`. A árvore de todos os membros/targets não foi executada; limpeza de segredo continua sem comprovação para o Ideal Mesh. Sem nota.

Todas as notas continuam N/D; nenhum gate aprovado. Atualizar por evidência, não por reputação. A leitura estática dos commits de release de FIPS v0.5.3, Freenet v0.2.176 e rust-libp2p v0.57.1 está em [A00-P0-STATIC-REVIEW](../analysis/A00-P0-STATIC-REVIEW-2026-12-11.md); a triagem preliminar dos lockfiles está em [A00-P1-OSV-TRIAGE](../analysis/A00-P1-OSV-TRIAGE-2026-12-11.md); o rastreamento parcial de chamadas e alcance está em [A00-P2-CALLPATH-REVIEW](../analysis/A00-P2-CALLPATH-REVIEW-2026-12-11.md); a comparação dos patches corrigidos está em [A00-P3-UPSTREAM-FIX-REVIEW](../analysis/A00-P3-UPSTREAM-FIX-REVIEW-2026-12-11.md); o inventário preliminar de licenças de dependências está em [A00-P4-LICENSE-METADATA](../analysis/A00-P4-LICENSE-METADATA-2026-12-11.md); o alcance das licenças em três perfis de dependências está em [A00-P5-LICENSE-PROFILE](../analysis/A00-P5-LICENSE-PROFILE-REVIEW-2026-12-11.md); a checagem pontual de sete crates está em [A00-P6-LICENSE-FILE-SPOTCHECK](../analysis/A00-P6-LICENSE-FILE-SPOTCHECK-2026-12-11.md); a varredura nominal das fontes registry no inventário P4 está em [A00-P7-LICENSE-FILE-INVENTORY](../analysis/A00-P7-LICENSE-FILE-INVENTORY-2026-12-11.md), com detalhes em [CSV P7](../analysis/A00-P7-LICENSE-FILES-2026-12-11.csv); a checagem nominal dos 88 membros locais está em [A00-P8-WORKSPACE-LICENSE-FILE-REVIEW](../analysis/A00-P8-WORKSPACE-LICENSE-FILE-REVIEW-2026-12-11.md), com caminhos em [CSV P8](../analysis/A00-P8-WORKSPACE-LICENSE-FILES-2026-12-11.csv). O conteúdo, a inclusão nos pacotes publicados, headers, assets, compatibilidade, definição de alvos, interoperabilidade e revisão humana continuam pendentes; essas lacunas não justificam notas.

| Candidato | Segurança 25 | Descentralização 20 | Rust 15 | Interop 15 | Desempenho 10 | Licença 10 | Manutenção 5 | Decisão |
|---|---|---|---|---|---|---|---|---|
| Freenet | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| FIPS | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Veilid | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Iroh | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| rust-libp2p | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Pubky / PKARR | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Reticulum | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Reticulum Rust | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Autonomi | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Nym | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Holochain | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Anywherelan | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| ShadowMesh | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Veil Network | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Proximity Internet Mesh | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| GhostWire | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| GhostMesh | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Dissent | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
| Lightning P2P | N/D | N/D | N/D | N/D | N/D | N/D | N/D | Pendente |
