# Ficha A00 — Veilid

**Estado:** parcial; auditoria, revisão humana e gate A00 pendentes. Nenhuma nota ou decisão de adoção.

## Identificação e escopo

- **Projeto / papel:** [Veilid](https://veilid.com/documentation/), framework/rede P2P com DHT, RPC e rotas privadas; não é apenas uma biblioteca de transporte. Papel possível: serviços/rede distribuída, com escopo diferente de FIPS, Iroh e rust-libp2p.
- **Release / commit auditado:** `v0.5.8`, `759da70be95497cfaa2e0bb8c122b16c8cac449e`; metadados e revisões estáticas em 11/12/2026.
- **Mantenedor:** repositório `veilid/veilid`; processo de resposta a vulnerabilidades, suporte e configuração de deployment não foram avaliados.
- **Toolchain/perfil:** workspace declara Rust 1.89; `veilid-core` usa Tokio no perfil default e oferece alternativas async-std/WASM. O perfil de produção do Ideal Mesh não está definido.

## Licença e dependências

- Os dez pacotes do workspace consultados declaram MPL-2.0. P9 confirmou que as listas Cargo dos crates `veilid-core` e `veilid-server` incluem `LICENSE.md`; demais pacotes, dependências transitivas e a forma final de distribuição precisam de consolidação. Esta ficha não é parecer jurídico.
- P10 observou `rustls 0.23.43` no lockfile e features `ring`, `logging` e `std` no perfil default de `veilid-core`. `prefer-post-quantum` não apareceu nesse grafo. O commit examinado ativa VLD0/Ed25519; comentários sobre VLD1 e primitivas pós-quânticas não comprovam suporte ativo.
- SBOM abrangente, triagem completa de advisories, features e alvos não foram concluídos.

## Arquitetura, interfaces e confiança

- A documentação e P10 descrevem UDP, TCP, WebSockets, DHT, RPC, bootstrap por registros DNS TXT substituíveis e relays/nós de suporte. A documentação aponta necessidade operacional de nós de suporte com disponibilidade e recursos; se algum deployment exige infraestrutura pública de terceiros permanece por verificar.
- A identidade do nó deriva da chave pública. P11 encontrou criação/validação e persistência de chaves em `__veilid_config`/TableStore cifrado, com chave de dispositivo apoiada pelo ProtectedStore. A disponibilidade de hardware/keychain e o fallback menos forte dependem de plataforma/configuração e não foram testados.
- P11 encontrou um caminho de erro de inicialização que interpola a chave secreta quando o par público/secreto recuperado não corresponde. P161 rastreou a propagação: o registro de componentes formata e registra o erro no log durante a inicialização, e `api_startup` retorna o erro ao chamador. A rede ainda não foi vinculada nesse estágio, então não foi encontrado caminho de resposta de protocolo a peer remoto. Destino do log e eventual exibição, retenção ou encaminhamento do erro pelo integrador permanecem sem revisão. [P161](../analysis/A00-P161-VEILID-ERROR-PROPAGATION-IROH-NOTICES-2026-12-12.md).
- P12 confirmou que `NodeInfo` e envelopes têm assinaturas verificadas no fluxo normal. Isso prova posse/integridade, não autorização de aplicação. P208 mostra que a deduplicação de envelopes usa timestamps em cache limitado, que pode evictar uma cópia ainda fresca sob volume. P209 rastreia `AppMessage`: se o envelope passar de novo pelo filtro e pelas validações RPC, o callback pode ser emitido novamente; o efeito depende do consumidor downstream. Com `bootstrap_keys` vazia, o bootstrap admite registros sem autenticar o emissor; a resposta posterior ainda precisa apresentar identidade/`NodeInfo` coerente e assinado. A configuração default consultada contém chaves confiáveis.
- Política de autorização por serviço/operação, IPC, administração local, atualização, telemetria, `unsafe`/FFI e limites de recursos permanecem sem revisão suficiente.

## Requisitos Ideal Mesh

- Há evidência parcial de identidade criptográfica, RPC autenticado no fluxo normal, DHT e rotas privadas.
- O modo sem chaves confiáveis de bootstrap conflita com uma confiança inicial baseada apenas em fonte/endereço; configuração e origem de bootstrap precisam de política explícita.
- O modelo de nós de suporte/relays precisa ser comparado ao requisito de não tornar VPS ou serviço externo obrigatório. A rede e as alternativas de deployment não foram medidas.
- **Anti-replay:** P208 encontra perda de estado de duplicatas por limite de 1024 timestamps por peer (contra janela default de 10 s) e por LRU de 16.384 peers; um envelope previamente assinado pode atravessar o filtro de novo após eviction. P209 mostra que, para `AppMessage`, a reaceitação pode emitir outra notificação RPC ao app, sem comprovar efeito duplicado de negócio. Exige avaliação/fix e teste de capacidade antes de qualquer adoção; idempotência do consumidor e outros handlers permanecem sem revisão.
- Não foi demonstrada interoperabilidade com candidatos, identidade Mesh Names, ACL/grants por serviço, recuperação/revogação de chave ou compatibilidade Edge.

## Verificações, riscos e decisão

- P9/P10/P11/P12/P161/P208/P209 cobrem intake, identidade/persistência, assinatura de peers/bootstrap, propagação do erro de inicialização, amostras de arquivos de licença e replay de envelope até a notificação RPC de `AppMessage`. Não houve build, teste, benchmark, interoperabilidade ou execução de rede nesta ficha.
- Riscos pendentes: segredo em log local e na mensagem devolvida ao integrador, com destino/retenção/diagnóstico não avaliados; bootstrap sem autenticidade quando lista de chaves é vazia; proteção contra replay perde estado em eviction, podendo repetir a notificação `AppMessage`, enquanto o efeito de negócio e a idempotência downstream não foram avaliados; fallback de proteção local por plataforma; dependência operacional de nós de suporte; licença/dependências; autorização de aplicação; `unsafe`/FFI e recuperação de identidade.
- Testes, benchmarks, SBOM abrangente, nota por critério e revisão humana: **N/D / pendentes**.
- **Decisão:** manter como candidato P0 a avaliar para serviços/rede distribuída, sem aprovação de adoção.

## Fontes fixadas

- [Triagem de Iroh/Veilid — P10](../analysis/A00-P10-IROH-VEILID-STATIC-INTAKE-2026-12-11.md)
- [Identidade, persistência e segredo em erro — P11](../analysis/A00-P11-IDENTITY-KEYS-REVIEW-2026-12-11.md)
- [Propagação do erro e alcance de log/API — P161](../analysis/A00-P161-VEILID-ERROR-PROPAGATION-IROH-NOTICES-2026-12-12.md)
- [Autenticação de peers e bootstrap — P12](../analysis/A00-P12-VEILID-PEER-AUTH-BOOTSTRAP-2026-12-11.md)
- [Replay de envelope após eviction — P208](../analysis/A00-P208-VEILID-ENVELOPE-REPLAY-CACHE-EVICTION-REVIEW-2026-12-13.md)
- [Efeito RPC do replay em AppMessage — P209](../analysis/A00-P209-VEILID-RPC-APP-MESSAGE-REPLAY-FOLLOWUP-2026-12-13.md)
- [Inventário de arquivos de licença em pacotes — P9](../analysis/A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md)
- [Manifesto `veilid-core` no commit fixado](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/Cargo.toml)
- [Configuração de chaves de bootstrap no commit fixado](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/veilid_config.rs#L448)
- [P13 — requisitos de identidade/autenticação](../analysis/A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md)
