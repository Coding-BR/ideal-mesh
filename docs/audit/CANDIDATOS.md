# Inventário de projetos candidatos — v0.9

Atualização de 15/12/2026 (P417): a comparação de FIPS, Freenet e rust-libp2p deve usar fichas por papel, pin e perfil; suas evidências de segurança, interop e desempenho não formam um ranking comum. P417 não atribui nota nem seleção; dependências e gates permanecem N/D. [P417](../analysis/A00-P417-ROLE-ALIGNED-EVIDENCE-MAP-DRAFT-2026-12-15.md).

Atualização de 15/12/2026 (P414): a exclusão de `PHASE_MSG1` em P413/P405 refere-se ao dispatcher FMP externo; o handshake FSP interno continua necessário e é carregado em frames FMP estabelecidos. Sem execução, nota ou seleção. [P414](../analysis/A00-P414-FIPS-V053-FMP-OUTER-VS-INNER-FSP-PHASES-2026-12-15.md).

Atualização de 15/12/2026 (P413): identificou que a topologia FMP não cria sessões FSP; o preflight multi-peer deve abrir e validar uma sessão de dados por spoke antes do backdate. Sem execução ou seleção. [P413](../analysis/A00-P413-FIPS-V053-FMP-FSP-SESSION-SETUP-ORDER-2026-12-15.md).

Atualização de 15/12/2026 (P412): P292-FIP-02 deve cruzar cutover/índices com dados exatos e heartbeat autenticado nos dois sentidos; isso ainda não foi integrado à fixture multi-peer. Sem execução ou seleção. [P412](../analysis/A00-P412-FIPS-V053-FMP-POST-CUTOVER-TRAFFIC-OBSERVABILITY-2026-12-15.md).

Atualização de 15/12/2026 (P411): confirmou getters existentes para observar papel, sessão e índices pendentes do peer no harness da crate; não requer accessor novo. Ainda sem fixture executada ou seleção. [P411](../analysis/A00-P411-FIPS-V053-FMP-PENDING-OBSERVER-ACCESS-2026-12-15.md).

Atualização de 15/12/2026 (P410): refina P292-FIP-02 para distinguir o slot de handler do limiter da pending de rekey em `ActivePeer`; `PendingLimit=0` no dispatcher serial não cobre concorrência. Sem execução, nota ou seleção. [P410](../analysis/A00-P410-FIPS-V053-FMP-LIMITER-VS-PROTOCOL-PENDING-2026-12-15.md).

Atualização de 15/12/2026 (P409): consolida por papel os pins prioritários e as lacunas que impedem nota/seleção: FIPS ARM32/FMP, Freenet P149 e rust-libp2p interop/Relay. P35, critérios G1, licenças e revisão independente seguem pendentes. [P409](../analysis/A00-P409-PRIORITY-CANDIDATES-GATE-READINESS-REBASELINE-2026-12-15.md).

Atualização de 15/12/2026 (P408): propõe comparar candidatos por papel com escala 0–5, mantendo pesos provisórios e N/D até aprovação de critérios e aceite P35. Não atribui notas ou seleciona fundação. [P408](../analysis/A00-P408-ROLE-ALIGNED-MATRIX-SCORING-DRAFT-2026-12-15.md).

Atualização de 15/12/2026 (P407): o retry FMP consome `now_ms`, faz um envio por candidato e só conta após sucesso; a perda T1 é retirada da fila do hub após envio loopback. Sem execução ou mudança de seleção. [P407](../analysis/A00-P407-FIPS-V053-FMP-RETRY-DRIVER-TIMING-RECHECK-2026-12-15.md).

Atualização de 15/12/2026 (P406): seam instala relógio uma vez, preserva tokens ao reancorar `last_refill`, avança instante monotônico e evita helpers de tempo real enquanto ativa. Sem patch, execução ou mudança de seleção. [P406](../analysis/A00-P406-FIPS-V053-FMP-FAKE-CLOCK-REANCHOR-AND-ADVANCE-SEMANTICS-2026-12-15.md).

Atualização de 15/12/2026 (P405): `start_handshake` é o ponto único para contar decisão por classe/resultado; o handler sequencial permite snapshots/deltas `cfg(test)` sem sincronização extra. Sem patch, execução ou mudança de seleção. [P405](../analysis/A00-P405-FIPS-V053-FMP-LIMITER-TEST-OBSERVER-PLACEMENT-2026-12-15.md).

Atualização de 15/12/2026 (P404): configuração `u64::MAX` passa a validação por ausência de teto; o hub precisa fixar overrides explícitos de burst e taxa, e a fixture deve observar ausência de iniciação local. Revisão estática, sem mudança de seleção. [P404](../analysis/A00-P404-FIPS-V053-HUB-RESPONDER-CONFIG-VALIDITY-2026-12-15.md).

Atualização de 15/12/2026 (P403): o harness `run_tree_test_with_configs` não inicia o tick RX periódico; a fixture pode controlar `check_rekey` e filas manualmente, respeitando um salto por passe. Sem execução ou mudança de seleção. [P403](../analysis/A00-P403-FIPS-V053-MULTIPEER-HARNESS-MANUAL-TICK-CONTROL-2026-12-15.md).

Atualização de 15/12/2026 (P402): P393/P399 agora incorporam o backdate dos dois ActivePeer por enlace e a configuração hub-responder, corrigindo as instruções da fixture. Sem patch/teste ou mudança de seleção. [P402](../analysis/A00-P402-FIPS-V053-MULTIPEER-FIXTURE-PRECONDITION-CONSOLIDATION-2026-12-15.md).

Atualização de 15/12/2026 (P401): para o hub responder a rekeys reais, os timestamps localmente avaliados precisam passar os gates de link/sessão de 30/10 s em ambas as pontas; envelhecer só o spoke não basta. Hub enabled com gatilho local u64::MAX; fixture ainda sem execução. Sem mudança de seleção. [P401](../analysis/A00-P401-FIPS-V053-HUB-SPOKE-REKEY-AGE-PRECONDITION-2026-12-15.md).

Atualização de 15/12/2026 (P400): pending responder que retém o msg2 tem hold default de 120 s; o clock fake do bucket e o now_ms não avançam o Instant real dessa retenção. O traço T0–T3 deve evitar espera real e confirmar a pending antes do retry. Revisão estática; sem execução ou mudança de seleção. [P400](../analysis/A00-P400-FIPS-V053-RESPONDER-PENDING-HOLD-CLOCK-TRACE-2026-12-15.md).

Atualização de 15/12/2026 (P399): agenda T0–T4 espaça retries com bucket burst 1/refill 1 token/s, mantém separados o descarte antes do handler e a recuperação de msg2, e prevê deltas 4 admitidos/2 RateLimit/0 PendingLimit. É refinamento estático; seam, fixture e execução continuam pendentes, sem mudança de seleção. [P399](../analysis/A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md).

Atualização de 15/12/2026 (P398): teste integrado do FIPS prova recuperação de msg2 perdido em um par, incluindo igualdade byte a byte e cutover; burst/refill compartilhado multi-peer continuam sem cobertura. Sem execução ou mudança de seleção. [P398](../analysis/A00-P398-FIPS-V053-LOST-REKEY-MSG2-RECOVERY-COVERAGE-2026-12-15.md).

Atualização de 15/12/2026 (P397): a perda seletiva por fila funciona no harness, mas cleanup não desregistra senders da registry loopback global. A fixture proposta deve reutilizar a mesma topologia em suas fases. Sem patch, execução ou mudança de seleção. [P397](../analysis/A00-P397-FIPS-V053-LOOPBACK-FIXTURE-ISOLATION-REVIEW-2026-12-15.md).

Atualização de 15/12/2026 (P396): seam do limiter test-only deve encaminhar o mesmo relógio a ambos os buckets e evitar helpers que reancoram com `Instant::now()`. Contadores propostos no resultado do wrapper; sem patch, execução ou mudança de seleção. [P396](../analysis/A00-P396-FIPS-V053-TEST-CLOCK-OBSERVER-COMPATIBILITY-2026-12-15.md).

Atualização de 14/12/2026 (P395): `check_rekey` lê o `current_addr` do peer e envia msg1 no mesmo transporte; combinado com P394, confirma a classificação EstablishedLink da fixture loopback hub-spoke. Sem execução, UDP real ou mudança de seleção. [P395](../analysis/A00-P395-FIPS-V053-REKEY-CURRENT-ADDRESS-SEND-TRACE-2026-12-14.md).

Atualização de 14/12/2026 (P394): endereço de origem no harness loopback é preservado até o peer ativo e coincide com a origem dos rekeys seguintes; confirma a classe pretendida da fixture P393. Evidência estática, sem execução, UDP real ou mudança de seleção. [P394](../analysis/A00-P394-FIPS-V053-ESTABLISHED-LINK-SOURCE-ADDRESS-TRACE-2026-12-14.md).

Atualização de 14/12/2026 (P393): traço de fixture com hub e três spokes para provar disputa no bucket FMP, recusa, refill, perda seletiva, retry e cutover. Desenho estático, sem teste ou mudança de seleção. [P393](../analysis/A00-P393-FIPS-V053-MULTIPEER-FMP-LIMITER-FIXTURE-TRACE-2026-12-14.md).

Atualização de 14/12/2026 (P392): testes Node/UDP confirmam a separação dos buckets Stranger e EstablishedLink, mas usam fontes sintéticas, não saturam EstablishedLink e não fazem refill/rekey multi-peer. Sem execução ou mudança de seleção. [P392](../analysis/A00-P392-FIPS-V053-ESTABLISHED-LIMITER-INTEGRATION-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P391): o pacote L pode ser replayado diretamente no handler após expiração; a pending do novo rekey pode reutilizar numericamente o índice liberado. A análise recomenda distinguir pending nova da sessão antiga na asserção. Sem reprodução ou mudança de seleção. [P391](../analysis/A00-P391-FIPS-V053-DRAIN-INDEX-REUSE-REPLAY-PROBE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P390): a fixture `stored_msg2` cobre drain expirado após 12 s, próxima msg1, adoção e liberação do índice; falta combinar essa sequência com H autenticado. Sem execução ou mudança de seleção. [P390](../analysis/A00-P390-FIPS-V053-HIGH-COUNTER-DRAIN-EXPIRY-TEST-DESIGN-2026-12-14.md).

Atualização de 14/12/2026 (P389): a fixture recria B com mesma identidade e startup epoch novo; P389 propõe testar frame autenticado baixo na sessão nova enquanto a sessão anterior em A retém H no drain. Sem execução ou mudança de seleção. [P389](../analysis/A00-P389-FIPS-V053-RESTART-REPLAY-EPOCH-TEST-DESIGN-2026-12-14.md).

Atualização de 14/12/2026 (P388): a fixture `rekey_parity` comporta a sequência autenticada H → rekey/cutover → frame antigo L durante drain → counter baixo na nova sessão. Usa counter semeado e não prova alcance natural. Sem execução ou mudança de seleção. [P388](../analysis/A00-P388-FIPS-V053-AUTHENTICATED-HIGH-COUNTER-REKEY-FIXTURE-DESIGN-2026-12-14.md).

Atualização de 14/12/2026 (P387): a fixture pode semear a sessão do peer usando acessores existentes; nenhum accessor Node/peer adicional é necessário. Somente setter `cfg(test)` em `NoiseSession`; sem execução ou mudança de seleção. [P387](../analysis/A00-P387-FIPS-V053-NODE-TEST-SESSION-ACCESS-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P386): fixture `connected_udp` existente pode verificar que nonce TX em `MAX` retorna `SendFailed` antes de dispatch e não produz novo datagrama. Propõe setter apenas `cfg(test)` e separa o consumo prévio de FSP no envio de dados. Sem execução ou mudança de seleção. [P386](../analysis/A00-P386-FIPS-V053-NODE-TX-NONCE-OVERFLOW-INTEGRATION-DESIGN-2026-12-14.md).

Atualização de 14/12/2026 (P385): a regressão terminal pode ficar num submódulo `#[cfg(test)]` de `noise/session.rs`, alcançando campos privados sem setter/API de produção. A camada Node ainda precisa de fixture integrada; sem teste ou mudança de seleção. [P385](../analysis/A00-P385-FIPS-V053-NONCE-TEST-SEAM-PLACEMENT-REVIEW-2026-12-14.md).

Atualização de 14/12/2026 (P384): no pin FIPS v0.5.3, os casos Noise com `u64::MAX` encontrados são de replay RX; falta exercício de `NonceOverflow` nos dois guards TX. P384 registra casos futuros inline/worker, sem nota ou seleção. [P384](../analysis/A00-P384-FIPS-V053-SEND-NONCE-OVERFLOW-COVERAGE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P383): há API de TokenBucket para horário explícito e agenda de retry controlável; falta seam no HandshakeRateLimiter e contagem de recusas no handler. O desenho test-only não altera nota ou seleção; sem patch/execução. [P383](../analysis/A00-P383-FIPS-V053-FMP-LIMITER-CLOCK-SEAM-DESIGN-2026-12-14.md).

Atualização de 14/12/2026 (P382): o teste de refill com relógio controlado cobre SessionSetup por link, não o bucket FMP compartilhado; a integração de rekey examinada continua em um par. P292-FIP-02 segue pendente, sem mudança de nota ou seleção. [P382](../analysis/A00-P382-FIPS-V053-REKEY-LIMITER-CLOCK-COVERAGE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P381): proposta de bancada P35 com peers em bridge Docker `--internal`, `RUN --network=none` e regra de egress direcionada ao backend. O gateway ainda pode alcançar host; regra e peer-to-peer não validados. Sem execução ou mudança de seleção. [P381](../analysis/A00-P381-DOCKER-INTERNAL-NETWORK-P35-CONTAINMENT-REVIEW-2026-12-14.md).

Atualização de 14/12/2026 (P380): release FIPS já tem teste de frames com header counter alto e AEAD inválida, mais heartbeat genuíno; não combina alta autenticada com rekey/drain. A lacuna do P292 segue delimitada e nenhuma nota muda. [P380](../analysis/A00-P380-FIPS-V053-HIGH-COUNTER-TEST-COVERAGE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P379): o estado do replay counter é por NoiseSession/época em ambos os pins; sessão nova de rekey/reconexão começa com janela própria, enquanto a época anterior pode permanecer no drain. A cobertura integrada desse cenário continua pendente; nenhuma nota ou seleção muda. [P379](../analysis/A00-P379-FIPS-HIGH-COUNTER-EPOCH-SCOPE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P378): proposta de escopo G1 em P378 separa dois peers Linux de bancada do smartphone/M1 e do daemon/SDK/G2. O perfil ainda depende de revisão do titular, Gate A00 e aceite P35; nenhum candidato foi aprovado ou selecionado. [P378](../analysis/A00-P378-G1-SCOPE-RECOMMENDATION-DRAFT-2026-12-14.md).

Atualização de 14/12/2026 (P377): no `core/main` `8b10914`, o instalador Unix ainda avisa e continua quando não encontra verificador; o teste-fonte confirma esse comportamento esperado. A release `v0.2.177` não lista `.sshsig`. P149-C2/C4 não atendidos e C5 parcial; nenhuma execução ou seleção. [P377](../analysis/A00-P377-FREENET-RELEASE-VERIFIER-FALLBACK-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P376): Freenet `core/main` `8b10914` tem instalador Unix com SSHSIG, mas `web/main` e endpoint ainda servem o blob `bdc988e` sem o fallback. Windows segue com paridade de blob `c5f5448`, porém sem `.sigset`. P149 continua aberto; sem execução ou seleção. [P376](../analysis/A00-P376-FREENET-LIVE-INSTALLER-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P375): no FIPS `master`, a máquina marca um counter recebido só após AEAD, mas os limites counter-based de rekey (`messages`/`soft`/`hard`) são sobre o TX local. Counter RX alto pode avançar janela sem teto de gap; possível efeito requer peer autenticado e não foi demonstrado. Não muda nota/seleção. [P375](../analysis/A00-P375-FIPS-MASTER-INBOUND-COUNTER-REKEY-REBASELINE-2026-12-14.md).

Atualização de 14/12/2026 (P374): no `master` FIPS `b3f8910`, a janela aumentou para 8192 e os três casts ARM32 permanecem; os testes vistos não contêm counters `2^32` e CI armv7 faz Clippy apenas. P292 exige o valor local de cada branch. Leitura estática, sem execução/seleção. [P374](../analysis/A00-P374-FIPS-MASTER-ARM32-REPLAY-REBASELINE-2026-12-14.md).

Atualização de 14/12/2026 (P373): na branch FIPS `maint` `968dc97`, os três caminhos ainda convertem `diff`/`shift` para `usize` antes do limite. P373 recomenda comparar em `u64` e acrescenta regressões isoladas no P292; proposta documental sem patch/teste, execução ARM32, nota ou seleção. [P373](../analysis/A00-P373-FIPS-MAINT-ARM32-REPLAY-NARROWING-REMEDIATION-2026-12-14.md).

Atualização de 14/12/2026 (P372): P292-FIP-01 foi corrigido à janela 2048 do pin: counters `0`, `2048` e `2^32+1`, depois replay autenticado de `0`. O intermediário é necessário por narrowing em `accept`. Sem execução, nota ou seleção. [P372](../analysis/A00-P372-P292-FIP01-ARM32-CRITERION-CORRECTION-2026-12-14.md).

Atualização de 14/12/2026 (P371): o run CI 49278500386 de `maint` passou, mas o job Android armv7 só executa `cargo ndk ... clippy --lib`; unit tests passam no runner Linux padrão. Isso não testa o alias ARM32 em runtime. P292-FIP-01 permanece aberto; sem nota ou seleção. [P371](../analysis/A00-P371-FIPS-MAINT-ARM32-CI-SCOPE-2026-12-14.md).

Atualização de 14/12/2026 (P370): o branch FIPS `maint` no SHA `968dc97` incorpora uma guarda para `accept` fora da janela e limite de ciphertext, mas `check` e o avanço de `accept` ainda estreitam counters para `usize`; não foi encontrado caso `2^32` nos testes direcionados. Não é release nem correção ARM32 demonstrada. [P370](../analysis/A00-P370-FIPS-MAINT-REPLAY-WINDOW-FOLLOWUP-2026-12-14.md).

Atualização de 14/12/2026 (P369): a replay window do FIPS v0.5.3 é 2048, corrigindo o número de P296. O counter intermediário 2048 é necessário para que o salto posterior limpe a bitmap apesar do narrowing também em `accept`. Os testes existentes permitem montar fixtures autenticadas Noise pós-handshake e FMP no worker, mas runtime ARM32 segue sem execução. Sem nota ou seleção. [P369](../analysis/A00-P369-FIPS-V053-ARM32-REPLAY-FIXTURE-QUALIFICATION-2026-12-14.md).

Atualização de 14/12/2026 (P368): a cobertura de relógio do master usa offsets simulados thread-local sob `cfg(test)`. `step_wall` não altera `SystemTime` e os testes não exercitam o tick loop/worker multi-thread. Qualifica a evidência de P366; sem execução ou mudança de nota/seleção. [P368](../analysis/A00-P368-FIPS-MASTER-IDLE-CLOCK-TEST-SEAM-QUALIFICATION-2026-12-14.md).

Atualização de 14/12/2026 (P367): a busca da árvore Rust completa do FIPS v0.5.3 localiza as chamadas de purge idle em `session.rs` com timestamps explícitos; o caso pós-silêncio cobre rekey pending, não o sweep. Nenhum hook de salto civil foi encontrado nos testes Rust segundo os padrões pesquisados. Resultado estático, sem execução e limitado ao source/padrões. Sem falha, nota ou seleção demonstrada. [P367](../analysis/A00-P367-FIPS-V053-WHOLE-TREE-IDLE-CLOCK-TEST-SEARCH-2026-12-14.md).

Atualização de 14/12/2026 (P366): o FIPS master tem testes-fonte que verificam purge idle com offsets virtuais de relógio para frente/para trás; a seam não ajusta o relógio do host. No arquivo de sessão dirigido do release v0.5.3, os casos de purge passam timestamps diretamente. Cobertura comparada por leitura estática, sem execução e limitada às fontes revisadas. Sem falha, nota ou seleção demonstrada. [P366](../analysis/A00-P366-FIPS-IDLE-WALL-CLOCK-TEST-COVERAGE-2026-12-14.md).

Atualização de 14/12/2026 (P365): a regra do purge idle FIPS mede last_activity nos dois pins, mas o release recebe timestamps de SystemTime/Unix ms e o master de relógio monotônico. Ajustes do relógio civil podem alterar o prazo apenas no release, por consequência estática sem reprodução. Notas e seleção não mudam. [P365](../analysis/A00-P365-FIPS-SESSION-IDLE-CLOCK-DOMAIN-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P364): no FIPS v0.5.3 e no master fixado em P360–P363, a expiração idle de sessão estabelecida mede last_activity de aplicação. rekey_completed_ms do release envelhece apenas o slot pending; as fontes dirigidas mantêm purge e transições de rekey em testes separados. Sem execução, falha demonstrada, nota ou seleção. [P364](../analysis/A00-P364-FIPS-V053-VS-MASTER-IDLE-REKEY-SEMANTICS-2026-12-14.md).

Atualização de 14/12/2026 (P363): no FIPS `master`, purge idle e rekey têm testes-fonte separados, sem o cenário combinado removido em P362. O teste removido usava dois nós in-process, não versões de binário diferentes. É uma lacuna de cobertura, não falha observada; release `v0.5.3` e seleção não mudam. [P363](../analysis/A00-P363-FIPS-IDLE-REKEY-TEST-COVERAGE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P362): FIPS `master` voltou a basear a expiração de sessão em dados de aplicação; o mantenedor cita incompatibilidade de comportamento em malha mista como razão para remover o prazo pós-rekey. É evidência do branch móvel, não do release `v0.5.3`; sem reprodução, nota ou seleção. [P362](../analysis/A00-P362-FIPS-MASTER-IDLE-REKEY-REVERSION-REVIEW-2026-12-14.md).

Atualização de 14/12/2026 (P361): leitura estática do Freenet `main` no SHA P360 confirma broker de geolocalização no shell com consentimento por app e revogação local; permanece o limite de uso posterior das coordenadas pelo app. Isso não altera a referência release `.177`, nota ou seleção. [P361](../analysis/A00-P361-FREENET-MAIN-GEOLOCATION-CONSENT-STATIC-REVIEW-2026-12-14.md).

Atualização de 14/12/2026 (P360): as releases fixadas em P292/P307 seguem nas mesmas tags e SHAs. FIPS `master` mudou desde P290; Freenet `main` mudou desde P265; rust-libp2p `master` segue no SHA P282. As diferenças atuais dos branches estão separadas dos releases e não mudam notas ou seleção. [P360](../analysis/A00-P360-UPSTREAM-REFERENCE-REBASELINE-2026-12-14.md).

Atualização de 14/12/2026 (P357): as árvores P356 foram repetidas no container Linux `rust:1.100.1-slim` por digest fixado, com rede desativada, mounts read-only e Cargo offline/locked; os resultados coincidem com Windows. Isso melhora a evidência de features host=target, mas não executa candidatos nem aceita P35. P292-LIB-03 e Gate A00 pendentes. [P357](../analysis/A00-P357-RUST-LIBP2P-LINUX-CONTAINER-FEATURE-TREE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P356): `cargo tree -e features --locked --offline` no SHA v0.57.1 confirma que o harness amplo ativa `aws-lc-rs` e `ring` no Rustls 0.23.45. Ring vem por DTLS e também por WebSocket/`futures-rustls`; no perfil mínimo Noise+QUIC, Rustls ativa AWS-LC e não `ring`. Host Windows com target Linux; sem build/teste, P35 e Gate A00 pendentes. [P356](../analysis/A00-P356-RUST-LIBP2P-EXACT-FEATURE-TREE-RECONCILIATION-2026-12-14.md).

Atualização de 14/12/2026 (P355): o conflito Rustls/WebRTC é estático no harness amplo do candidato v0.57.1; o SBOM P218 do perfil mínimo Noise+QUIC não inclui `webrtc`/`dtls`, e P40 mostra configuração TLS QUIC com AWS-LC explícito. O SBOM não registra features Rustls e não há runtime do candidato; P292-LIB-03 e Gate A00 seguem pendentes. [P355](../analysis/A00-P355-RUST-LIBP2P-CANDIDATE-WEBRTC-PROVIDER-SCOPE-2026-12-14.md).

Atualização de 14/12/2026 (P354): as três falhas QUIC v1 do native em P352 ocorreram quando `native-rust-libp2p-head` era o dialer; Python, JVM e C tiveram sucesso como dialers contra o native. A assimetria delimita o próximo diagnóstico, mas não identifica qual extremidade causou a falha nem valida o SHA candidato. [P354](../analysis/A00-P354-RUST-LIBP2P-QUIC-INTEROP-DIRECTIONAL-RESULTS-2026-12-14.md).

Atualização de 14/12/2026 (P353): o panic de `CryptoProvider` nos casos WebRTC Direct do P352 coincide com `ring` ativado pelo DTLS webrtc-rs e `aws-lc-rs` por `libp2p-tls`; o lock mostra ambos no Rustls 0.23. A causa é explicação estática forte, ainda sem feature-tree reproduzida ou correção validada. A escolha de provider depende de revisão cripto/FIPS. [P353](../analysis/A00-P353-RUST-LIBP2P-WEBRTC-RUSTLS-PROVIDER-FEATURE-RECONCILIATION-2026-12-14.md).

Atualização de 14/12/2026 (P352): no `master` upstream SHA `7105dc9`, os builders Edition 2024 passaram; o job Chromium registrou 10/10 sucessos. Native registrou 22/25 pares QUIC v1 bem-sucedidos e falhou 23/23 WebRTC Direct, com panic de provider Rustls; três pares QUIC falharam sem causa atribuída. Esse SHA não é o candidato v0.57.1 e não satisfaz P35. [P352](../analysis/A00-P352-RUST-LIBP2P-POST-CANDIDATE-INTEROP-RESULTS-2026-12-14.md).

Atualização de 14/12/2026 (P351): a falha Chromium P350 vem do parser do `cargo-chef` v0.1.62, apesar do estágio Rust 1.88; a falha native vem de Cargo 1.84.0 frente ao requisito 1.88.0 do workspace. Ambos param em `cargo chef prepare`; os testes continuam sem execução. A correção precisa atualizar e fixar os dois caminhos de imagem e repetir os jobs. [P351](../analysis/A00-P351-RUST-LIBP2P-INTEROP-EDITION-2024-IMAGE-FAILURE-ROOT-CAUSE-2026-12-14.md).

Atualização de 14/12/2026 (P350): os logs do run rust-libp2p resolvem test-plans@master para SHA f5a4177001670e956befacc63c3fc97ab8d0a44e. Os jobs Chromium/native falharam antes do teste por incompatibilidade com edition 2024 e pularam a suíte de transporte. A matriz de 216 casos native é reconstrução estática, não cobertura executada; interop, P35, nota e seleção permanecem pendentes. [P350](../analysis/A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md).

Atualização de 14/12/2026 (P349): no perfil rust-libp2p v0.57.1 Linux Noise+QUIC, 28/28 scripts de build correspondem aos pins (25 byte a byte, três após normalização), e os 195 archives registry conferem com P219. Isso não fecha os crates completos: ring mantém 106 membros pregenerated/ sem recibo de proveniência integral. O recibo P35 ainda deve controlar a rota AWS-LC e wrappers; laboratório/egress, teste comparativo, nota e seleção permanecem pendentes. [P349](../analysis/A00-P349-RUST-LIBP2P-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md).

Atualização de 14/12/2026 (P310): para FIPS v0.5.3 em Linux GNU, `default=[]` ainda seleciona BlueZ/DBus; o entrypoint consulta `.git`, e `ci-local.sh --build-only` não satisfaz sozinho P35 offline/não-root. Prerequisitos e comando proposto, sem execução, estão em [P310](../analysis/A00-P310-FIPS-NATIVE-BUILD-ENTRYPOINT-P35-REVIEW-2026-12-14.md).

Atualização de 14/12/2026 (P311): o build transitivo FIPS Linux também precisa de libclang compartilhada e headers UAPI Linux por rustables/bindgen, além de toolchain C. O caminho Cargo registry do ring Linux usa assembly pré-gerados; P35 continua sem execução. [P311](../analysis/A00-P311-FIPS-NATIVE-BUILD-DEPENDENCY-SCRIPTS-2026-12-14.md).

Atualização de 14/12/2026 (P312): o lock Cargo não fixa headers UAPI Linux nem libclang usados no bindgen de rustables; o recibo P35 deve registrar versões/hashes dos inputs e do sys.rs gerado. Sem geração ou comparação. [P312](../analysis/A00-P312-RUSTABLES-BINDGEN-INPUT-PINNING-2026-12-14.md).

Atualização de 14/12/2026 (P313): P217/P218 cobrem normal/build e excluem dev; exemplos e suites de teste P292 exigem cache suplementar. O runtime FIPS 32-bit também precisa de perfil próprio. [P313](../analysis/A00-P313-SBOM-TEST-PROFILE-COVERAGE-2026-12-14.md).

Atualização de 14/12/2026 (P300): no run do pin, `Test libp2p` passou com all-features e build sem features; as imagens de interop falharam antes dos testes por incompatibilidade com edition 2024. O CI não declara o perfil exato Noise+QUIC, e a matriz externa usa `test-plans@master`. Sem execução local ou escolha de transporte. [P300](../analysis/A00-P300-RUST-LIBP2P-NOISE-QUIC-INTEROP-COVERAGE-2026-12-14.md).

Atualização de 14/12/2026 (P299): no pin rust-libp2p v0.57.1, renovar com a cota global cheia é recusado; com vaga, renovação continua sujeita aos limitadores de taxa. Cobertura encontrada só usa defaults e não fecha buckets customizados. Política e validação pendentes. [P299](../analysis/A00-P299-RUST-LIBP2P-V0571-RELAY-RENEWAL-PIN-REVIEW-2026-12-14.md).

Atualização de 14/12/2026 (P298): P292-FIP-03 agora separa o gatilho de rekey e o overflow do nonce no release, e pede runtime ARM32 para a janela e fixtures distintas para recepção/envio FMP. Plano documental, sem nota ou seleção. [P298](../analysis/A00-P298-P292-FIP03-RELEASE-TEST-CRITERIA-REFINEMENT-2026-12-14.md).

Atualização de 14/12/2026 (P297): no FIPS v0.5.3, 65.536 envios disparam rekey, mas não limitam o nonce FMP; abandono de tentativa preserva estaticamente a sessão atual. Isso não demonstra que retries falhem continuamente em deployment. Sem nota ou seleção. [P297](../analysis/A00-P297-FIPS-V053-FMP-COUNTER-REKEY-REACHABILITY-2026-12-14.md).

Atualização de 14/12/2026 (P296): no FIPS v0.5.3, a conversão da distância para usize no caminho de produção Noise/FMP pode aliasar um counter antigo após a aceitação autenticada de um valor acima de 2^32 em ARM32. A análise é estática, não demonstra alcance por peer honesto e não altera notas ou seleção. [P296](../analysis/A00-P296-FIPS-V053-ARM32-REPLAY-PRODUCTION-PATH-2026-12-14.md).

Data: 10/12/2026. P0 = primeira rodada; P1 = especialidades; P2 = triagem exploratória. Nenhum candidato teve auditoria A00 concluída, foi compilado ou integrado. Links P2 são pistas da pesquisa anterior, não certificação de existência ou qualidade. As linguagens são indicações iniciais, a confirmar no commit auditado.

Atualização de 14/12/2026 (P293): critérios G1 continuam propostos até decisão do titular sobre escopo, plataformas, pareamento e aceite; perfis P25/P35 são de bancada. Sem pontuação ou seleção. [P293](../analysis/A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md).

Atualização de 14/12/2026 (P292): plano por pin define testes de replay ARM32/rekey, bootstrap/recovery, Relay e transporte Noise+QUIC, sem tratar os candidatos como equivalentes. É plano documental; nenhum teste/build ou nota foi produzido. [P292](../analysis/A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).

Atualização de 14/12/2026 (P291): rebaseline após P266–P290. Os três comparadores seguem sem builds/testes/interoperabilidade local, notas ou seleção; os bloqueios de P149, Relay, replay ARM32 e revisão independente continuam explícitos. Gate A00 pendente. [P291](../analysis/A00-P291-GATE-READINESS-REBASELINE-2026-12-14.md).

Atualização de 14/12/2026 (P290): rechecagem do FIPS `master` confirma que o narrowing da replay window permanece; o CI armv7 passou só por Clippy e não executa regressão anti-replay em 32 bits. Sem mudança de nota, seleção ou estado N/D da matriz. [P290](../analysis/A00-P290-FIPS-ARM32-REPLAY-CURRENT-CI-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P288): oito critérios verificáveis agora definem a evidência necessária para fechar P149 no bootstrap Freenet. Unix segue sem fail-closed na falta de autenticação e o endpoint não acompanha `core/main`; Windows tem Authenticode nos executáveis, mas não `.sigset`. Sem mudança de nota, seleção ou estado N/D da matriz. [P288](../analysis/A00-P288-P149-BOOTSTRAP-CLOSURE-CRITERIA-2026-12-14.md).

Atualização de 14/12/2026 (P287): o endpoint PowerShell servido coincide por Git blob com `freenet-core/main` e o mirror atual. Confirma que o código de Authenticode de P285 é o publicado, embora `.sigset` não seja verificado. Nenhuma nota ou seleção muda. [P287](../analysis/A00-P287-FREENET-WINDOWS-INSTALLER-LIVE-MIRROR-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P286): a branch `core/main` configura geração e gates para `.sshsig`, mas a release e o endpoint Unix servem script antigo sem usá-la. A branch também permite seguir sem assinatura quando falta qualquer verificador. Nenhuma nota ou seleção muda. [P286](../analysis/A00-P286-FREENET-UNIX-INSTALLER-SSHSIG-ROLLOUT-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P285): no bootstrap PowerShell, Authenticode protege os executáveis extraídos mesmo sem OpenSSL 3+, mas o instalador não verifica `.sigset`; o job Windows da v0.2.177 passou assinatura e validação. P149 continua aberto; nenhuma nota ou seleção muda. [P285](../analysis/A00-P285-FREENET-WINDOWS-BOOTSTRAP-AUTHENTICODE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P284): a recuperação Freenet é manual; o run v0.2.177 passou pelo fluxo normal e pulou o artefato de recovery. A documentação pede assinatura offline, mas não fixa como obter/autenticar o signer; também faltam ensaio público, prova de custódia ou limiar objetivo de adoção antes de elevar PQ_SIGNING_FIRST_VERSION. Sem mudança de nota ou seleção. [P284](../analysis/A00-P284-FREENET-MANUAL-RECOVERY-SIGNING-ROTATION-AUDIT-2026-12-14.md).

Atualização de 14/12/2026 (P283): o fluxo híbrido v0.2.177 exige keysets não placeholder e gera .sigset Ed25519 + ML-DSA-87, auto-verificado e conferido pelo binário novo, v0.2.176 e v0.2.172; o canário v0.2.176 -> v0.2.177 passou. P149 permanece aberto porque os instaladores consultados não consomem .sigset; nenhuma nota ou seleção muda. [P283](../analysis/A00-P283-FREENET-HYBRID-SIGSET-SIGNING-AND-COMPATIBILITY-GATE-2026-12-14.md).

Atualização de 14/12/2026 (P282): #6365 e #6849 continuam abertos e sem aprovação; não há job de teste concluído nos heads. #6365 está 263 commits atrás e #6849, 7; Actions mantém CI/interop `action_required` e Semantic PR `startup_failure` no #6849. O limite N+1 segue no `master`. Sem mudança de nota ou seleção. [P282](../analysis/A00-P282-RUST-LIBP2P-RELAY-PR-CHECK-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P281): a release Freenet `v0.2.177` publica `.sigset` híbrido para o updater, mas os instaladores não o consomem. O bootstrap shell mantém fallback permissivo sem `.sshsig`/verificador; o instalador PowerShell tem uma checagem Authenticode separada. P149 permanece aberto para o shell; nenhuma nota ou seleção muda. [P281](../analysis/A00-P281-FREENET-BOOTSTRAP-SIGSET-ROLLOUT-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P280): FIPS v0.5.3 tem cobertura de rekey com um par e perda de msg2, mas a revisão dirigida não encontrou integração multi-peer com recusa do bucket EstablishedLink e recuperação após refill/backoff. Sem mudança de nota ou seleção. [P280](../analysis/A00-P280-FIPS-V053-INTEGRATED-REKEY-LIMITER-COVERAGE-2026-12-14.md).

Atualização de 14/12/2026 (P279): o risco de desalinhamento entre gatilho por contador e bucket de rekey também existe no release candidato FIPS `v0.5.3`. A janela inicial de 15 s permanece; o ciclo de release pode incluir um sexto `msg1` no rung de 31 s. Sem mudança de nota ou seleção. [P279](../analysis/A00-P279-FIPS-V053-MSG-TRIGGER-BUCKET-APPLICABILITY-2026-12-14.md).

Atualização de 14/12/2026 (P278): derivação do bucket usa after_secs; o gatilho por 65.536 mensagens pode ocorrer antes do timer e sem jitter. A oferta calculada de 640 msg1 em 15 s excede os 224 tokens disponíveis no cenário alinhado com perda de todas as respostas. Risco condicional, sem medição ou mudança de nota. [P278](../analysis/A00-P278-FIPS-MSG-TRIGGER-ESTABLISHED-BUCKET-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P277): testes dirigidos cobrem limiter, retries e handler em fixtures separadas; não encontramos integração multi-peer para recusas do bucket estabelecido e progresso após backoff. Conclusão limitada às fontes examinadas, sem execução ou indicação de defeito. [P277](../analysis/A00-P277-FIPS-REKEY-LIMITER-TEST-COVERAGE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P276): bucket estabelecido default atende a taxa média, mas uma onda de retries sem resposta pode exceder a janela curta; trigger temporal tem jitter e trigger por mensagens não. P276 também corrige P272: o RX serial torna `PendingLimit` inalcançável no caminho de produção atual. Sem medição ou execução. [P276](../analysis/A00-P276-FIPS-ESTABLISHED-MSG1-RETRY-BURST-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P275): filtro default INFO suprime logs DEBUG de recusa/rekey; há override por target em RUST_LOG, mas a recusa inclui endereço por evento. [P275](../analysis/A00-P275-FIPS-DEBUG-LOG-DEFAULT-FILTER-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P274): timeout do rekey de link FMP gera log DEBUG no iniciador, sem contador `show_metrics`; `session.rekey_unanswered` é específico de FSP. [P274](../analysis/A00-P274-FIPS-FMP-REKEY-INITIATOR-OBSERVABILITY-2026-12-14.md).


Atualização de 14/12/2026 (P273): a recusa de `msg1` por taxa aparece somente em evento DEBUG, sem contador `HandshakeStats`/`show_metrics`; P276 esclarece que `pending_limit` não ocorre no caminho de produção serial atual. Heartbeat ainda pode renovar liveness durante recusa por taxa. [P273](../analysis/A00-P273-FIPS-MSG1-LIMITER-OBSERVABILITY-2026-12-14.md).

Atualização de 14/12/2026 (P272/P276): o contador é compartilhado, mas o RX serial impede ocupação simultânea acima de um e torna `PendingLimit` inalcançável na produção atual. A hipótese operacional de P272 fica corrigida em P276. [P272](../analysis/A00-P272-FIPS-SHARED-PENDING-HANDSHAKE-LIMIT-2026-12-14.md), [P276](../analysis/A00-P276-FIPS-ESTABLISHED-MSG1-RETRY-BURST-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P271): o bucket de `msg1` para links estabelecidos é compartilhado no nó e pode recusar mensagens antes do core, enquanto heartbeats separados seguem renovando liveness. Bucket de estranhos é isolado; defaults derivados e overrides foram conferidos. Risco de atraso condicional, sem falha permanente ou exploração demonstrada. [P271](../analysis/A00-P271-FIPS-ESTABLISHED-MSG1-RATE-LIMIT-LIVENESS-2026-12-14.md).

Atualização de 14/12/2026 (P270): heartbeats FIPS enviados por ambos os peers a cada 10 s no default podem renovar liveness sem dados de aplicação; o recebimento não gera eco. Teste-fonte de par idle dura 40 s, mas não cobre falha seletiva do rekey nem retries combinados. Sem adoção. [P270](../analysis/A00-P270-FIPS-PERIODIC-HEARTBEAT-REKEY-LIVENESS-2026-12-14.md).

Atualização de 14/12/2026 (P269): o shell FIPS suprime reap apenas durante `Init`; retries podem ocorrer enquanto o timeout de silêncio configurado não venceu. Depois disso, um `Init` ativo pode adiar reap em até 30 s, seguido pelo sweep. Default de 30 s, sem teto de retries agregado no core; liveness contínua e alcance operacional não medidos. Sem adoção. [P269](../analysis/A00-P269-FIPS-REKEY-LIVENESS-SHELL-REAP-2026-12-14.md).

Atualização de 14/12/2026 (P268): no FIPS `master`, timeout e backoff tratam cada tentativa de rekey, mas tentativas podem se repetir sem cutover enquanto o epoch atual continua; o source não limita o counter antes de `2^32`. Alcance operacional, runtime 32-bit e exploração seguem sem demonstração; sem adoção. [P268](../analysis/A00-P268-FIPS-REKEY-RETRY-COUNTER-REACHABILITY-2026-12-14.md).

Atualização de 14/12/2026 (P267): #6849 contorna o teto global durante renovações, mantendo os rate limiters configurados; o teste usa os defaults e não cobre esgotamento customizado. Nenhuma decisão de adoção ou política. [P267](../analysis/A00-P267-RUST-LIBP2P-RELAY-RENEWAL-RATE-LIMITER-SCOPE-2026-12-14.md).

Atualização de 14/12/2026 (P266): PRs #6365 e #6849 propõem correções distintas de admissão/renovação do Circuit Relay. Ambos permanecem abertos e não alteram os pins integrados; nenhum candidato aprovado. [P266](../analysis/A00-P266-RUST-LIBP2P-RELAY-RESERVATION-PR-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P265): rebaseline após P253–P264; branches prioritárias permanecem nos SHAs registrados, mas proveniência, revisão integral, testes comparativos, interop, benchmarks e avaliação humana seguem pendentes. Nenhum candidato aprovado. [P265](../analysis/A00-P265-GATE-READINESS-REBASELINE-2026-12-14.md).

Atualização de 14/12/2026 (P264): recheck P99/P100 confirma que as flags de probes continuam opt-in por padrão, mas `true` persistido não pode ser desligado individualmente via CLI/env. Deployment de gateways não verificado; nenhum candidato aprovado. [P264](../analysis/A00-P264-FREENET-PROBE-OPT-OUT-PRECEDENCE-RECHECK-2026-12-14.md).

Atualização de 14/12/2026 (P263): recheck dos limites P179 no release `v0.2.177` e `main` atual confirma os casos condicionais de opt-out local com TOML inválido e leitores que ignoram JSON local após falha de persistência. Sem aprovação de candidato. [P263](../analysis/A00-P263-FREENET-LOCAL-CONFIG-FINDINGS-RECHECK-2026-12-14.md).

Atualização de 13/12/2026 (P262): o problema de precedência da telemetria principal P95 é do release antigo `v0.2.176`; #6785 corrige o release-base `v0.2.177` e o `main` consultado. Ainda assim, o default segue ligado e há comportamento especial de opt-out em `freenet local`. Sem aprovação de candidato. [P262](../analysis/A00-P262-FREENET-TELEMETRY-OPT-OUT-PRECEDENCE-RECHECK-2026-12-13.md).

Atualização de 13/12/2026 (P261): `directories@6.0.0` no perfil Freenet continua sem o objeto Git do SHA declarado; a busca adicional localizou apenas metadata vendorizado, sem fonte independente. Nenhum commit alternativo foi escolhido e nenhum candidato é aprovado. [P261](../analysis/A00-P261-DIRECTORIES-PIN-PUBLIC-CODE-SEARCH-2026-12-13.md).

Atualização de 13/12/2026 (P260): o recheck público de `ring` e `tracing` acrescenta um pedido de proveniência sem resposta e confirma que o issue de `tracing` segue sem retorno humano. As diferenças de archive P235 continuam abertas; nenhum candidato ou crate é aprovado. [P260](../analysis/A00-P260-RING-TRACING-PUBLIC-PROVENANCE-RECHECK-2026-12-13.md).

Atualização de 13/12/2026 (P252): SBOMs, checksums, reconciliação documental de source/licenças e atlas cobrem perfis selecionados de FIPS `v0.5.3`, Freenet `v0.2.177` e rust-libp2p `v0.57.1`. Isso amplia o inventário, mas nenhum candidato foi aprovado: validação comparativa de runtime, laboratório, notas, fallback e revisão humana continuam pendentes. [Quadro A00](../analysis/A00-P252-GATE-READINESS-UPDATE-2026-12-13.md).

Atualização de 13/12/2026 (P259): os cinco crates P245 têm 91/91 source blobs iguais aos pins; diferenças de Cargo.lock e da listagem hex-conservative permanecem explícitas. Nenhum candidato é aprovado. [P259](../analysis/A00-P259-LOCK-YANKED-ARCHIVE-SOURCE-COMPARISON-2026-12-13.md).

Atualização de 13/12/2026 (P258): redb, gimli e object têm listagem explícita igual ao archive e 245/245 source blobs iguais aos commits fixados. A listagem contorna os membros auxiliares P244; nenhum candidato é aprovado. [P258](../analysis/A00-P258-WORKSPACE-DEFAULT-PACKAGE-SOURCE-COMPARISON-2026-12-13.md).

Atualização de 13/12/2026 (P257): os dois últimos artifacts P243 têm comparação de source estática: 30/32 arquivos de http e 43/44 de reqwest coincidem com os commits pinados. Diferenças de versão e changelog de release ficam registradas; nenhum candidato é aprovado. [P257](../analysis/A00-P257-HTTP-REQWEST-UPSTREAM-SOURCE-COMPARISON-2026-12-13.md).

Atualização de 13/12/2026 (P256): a comparação de directories-next@2.0.0 no subcrate correto encontrou 11/11 blobs source iguais ao archive. Com P255, três linhas P243 foram esclarecidas por comparação de conteúdo e membership; http e reqwest seguem pendentes. Nenhum candidato aprovado. [P256](../analysis/A00-P256-DIRECTORIES-NEXT-WORKSPACE-SOURCE-COMPARISON-2026-12-13.md).

Atualização de 13/12/2026 (P255): duas dependências de workspace nos perfis FIPS/Freenet (`rand_chacha`, `dirs-sys-next`) foram comparadas pelos paths corretos e coincidem byte a byte com os crates. Isso corrige a seleção do comparador para essas linhas; não conclui a auditoria nem aprova dependências. [P255](../analysis/A00-P255-WORKSPACE-CRATE-SOURCE-COMPARISON-2026-12-13.md).

Atualização de 11/12/2026: há leitura estática parcial, apenas nos commits de release, para FIPS, Freenet e rust-libp2p. Nenhuma auditoria A00 foi concluída, nenhuma nota foi atribuída e nenhuma adoção foi aprovada. Evidências e limites estão em [A00-P0-STATIC-REVIEW](../analysis/A00-P0-STATIC-REVIEW-2026-12-11.md).

| Projeto | Prioridade | Linguagem | Área | Questão de auditoria |
|---|---|---|---|---|
| [Freenet](https://github.com/freenet/freenet-core) | P0 | Rust | Serviços distribuídos e estado de aplicações | Identidade, persistência, contratos, dependências de bootstrap; não confundir com roteador IP. |
| [FIPS](https://github.com/jmcorgan/fips) | P0 | Rust | Roteamento IP e transportes heterogêneos | Auditar endereçamento, roteamento, NAT, mobilidade, ARM64 e possibilidade de reutilizar o núcleo. |
| [Veilid](https://veilid.com/documentation/) | P0 | Rust | Framework P2P, privacidade e daemon | Obter repositório oficial pelo site; analisar metadados, modelo de confiança e bootstrap. |
| [Iroh](https://github.com/n0-computer/iroh) | P0 | Rust | Conectividade P2P e transferência | Identidade, relays configuráveis, descoberta, interoperabilidade e comparação com libp2p. |
| [rust-libp2p](https://github.com/libp2p/rust-libp2p) | P0 | Rust | Motor de rede modular de referência | DHT, relay, NAT, QUIC, TCP; baseline para comparar as alternativas. |
| [Pubky / PKARR](https://github.com/pubky/pkarr) | P0 | Rust | Resolução de nomes por chaves públicas | Registros assinados, dependência DHT/relays, expiração e conflitos de nomes amigáveis. |
| [Reticulum](https://github.com/markqvist/Reticulum) | P0 | Python (referência) | Redes físicas e comunicação intermitente | Referência de protocolo apenas; avaliar licença e interoperabilidade, sem runtime Python obrigatório. |
| [Reticulum Rust — Rusticulum (referência)](https://github.com/jrl290/Reticulum-rust) | P2 | Rust (referência) | Implementação WIP | README declara API instável e diz que o projeto não é alternativa para uso externo; manter como referência exploratória. |
| [rsReticulum](https://github.com/ratspeak/rsReticulum) | P0 | Rust | Implementação alternativa | Estado experimental; comparar protocolo, baseline, licença e interoperabilidade. |
| [Reticulum-rs (Beechat)](https://github.com/BeechatNetworkSystemsLtd/Reticulum-rs) | P0 | Rust | Implementação alternativa e daemon | Verificar paridade, interfaces e proveniência/compatibilidade da licença MIT declarada. |
| [rns-rs](https://github.com/lelloman/rns-rs) | P0 | Rust | Implementação alternativa | Conferir baseline upstream, vetores, interop declarada, dependências e licença. |
| [Autonomi](https://github.com/WithAutonomi) | P0 | Rust | Armazenamento e economia de recursos | Examinar dependência de token, rede externa, incentivos e disponibilidade; uso opcional. |
| [Nym](https://github.com/nymtech/nym) | P1 | Rust | Privacidade e metadados | Modelo de adversário, latência, incentivos e dependências; não prometer anonimato. |
| [Holochain](https://github.com/holochain/holochain) | P1 | Rust | Aplicações distribuídas | Modelo de estado, regras de validação e licença CAL; compatibilidade jurídica e técnica. |
| [Anywherelan](https://github.com/anywherelan/awl) | P1 | Go (referência) | VPN comunitária | Referência de comportamento; não importar runtime Go para o núcleo. |
| [ShadowMesh](https://github.com/Antismart/shadowmesh) | P2 | A confirmar | Hospedagem distribuída | Confirmar identidade do projeto, código, licença e maturidade antes de qualquer teste. |
| [Veil Network](https://github.com/veilnetwork/veil) | P2 | Rust (candidato) | Overlay e criptografia híbrida | Verificar padrões, dependências e auditorias; sem reutilização automática. |
| [Proximity Internet Mesh](https://github.com/astervia/proximity-internet-mesh) | P2 | A confirmar | Compartilhamento de conexão | Confirmar existência, manutenção, licenças e funcionamento real. |
| [GhostWire](https://github.com/Phantomojo/GhostWire-secure-mesh-communication) | P2 | A confirmar | Comunicação mesh | Confirmar existência, manutenção, licenças e funcionamento real. |
| [GhostMesh](https://github.com/NeyorDEV/ghostmesh) | P2 | A confirmar | Rede mesh | Confirmar existência, manutenção, licenças e funcionamento real. |
| [Dissent](https://github.com/Kaakati/dissent) | P2 | A confirmar | Comunicação em grupo | Referência de aplicação; confirmar existência e maturidade. |
| [Lightning P2P](https://github.com/Kerim-Sabic/lightning-p2p) | P2 | A confirmar | Transferência e mensagens | Confirmar existência e maturidade; evitar duplicação do transporte. |

Atualização de 11/12/2026: fontes fixadas para leitura estática de Iroh `v1.6.0` (`n0-computer/iroh`, commit `9432590936f1bb9b7ad6d3933d5584c0da1478fd`) e Veilid `v0.5.8` (`veilid/veilid` no GitLab, commit `759da70be95497cfaa2e0bb8c122b16c8cac449e`). A triagem de papéis, manifests e grafo TLS está em [A00-P10-IROH-VEILID-STATIC-INTAKE](../analysis/A00-P10-IROH-VEILID-STATIC-INTAKE-2026-12-11.md); sem notas ou adoção.

Atualização de 11/12/2026: revisão estática de identidade, autenticação de peers e persistência de chaves nos mesmos commits está em [A00-P11-IDENTITY-KEYS-REVIEW](../analysis/A00-P11-IDENTITY-KEYS-REVIEW-2026-12-11.md). Um caminho de erro do Veilid interpola a chave secreta se as chaves persistidas não corresponderem; alcance adicional não foi rastreado. Sem notas ou adoção.

Atualização de 12/12/2026 — P160: criadas [ficha parcial Iroh](FICHA-IROH.md) e [ficha parcial Veilid](FICHA-VEILID.md) nos commits fixados por P10. Identidade, bootstrap e amostra de licença estão resumidos; lacunas e pontos não verificados continuam N/D. Sem seleção ou adoção. [Relatório](../analysis/A00-P160-IROH-VEILID-PARTIAL-FICHAS-2026-12-12.md).

Atualização de 12/12/2026 — P161: o erro Veilid que formata a chave secreta é registrado pelo log do inicializador e retornado por `api_startup`; o caminho ocorre antes do vínculo de rede, sem resposta a peer remoto demonstrada. Os avisos BSD3 dos crates Iroh confirmam conteúdo Tailscale derivado e escopo parcial (`iroh` aponta `src/socket**`); reconciliação de distribuição permanece pendente. Fichas parciais, sem nota ou adoção. [Relatório](../analysis/A00-P161-VEILID-ERROR-PROPAGATION-IROH-NOTICES-2026-12-12.md).

Atualização de 12/12/2026 — P162: no FIPS v0.5.3, `IdentityConfig`/`Config` derivam `Debug` com o `nsec` configurado; consumidor que formatar ou registrar esses objetos pode expor a chave. Não foi localizado log automático de `Config` no trecho de inicialização revisto; `Identity` tem `Debug` redigido. Ficha permanece parcial, sem nota ou adoção. [Relatório](../analysis/A00-P162-FIPS-CONFIG-SECRET-DEBUG-REVIEW-2026-12-12.md).

Atualização de 12/12/2026 — P163: no Freenet v0.2.176, `Config` deriva `Debug`, mas `Secrets` usa formatação manual redigida e Serde pula keypair/cipher/nonce; `SecretArgs` guarda caminhos. O teste-fonte cobre cipher e nonce, sem validar especificamente a keypair. Paths podem aparecer em diagnóstico; ficha parcial, sem nota ou adoção. [Relatório](../analysis/A00-P163-FREENET-CONFIG-SECRET-DEBUG-REDACTION-REVIEW-2026-12-12.md).

Atualização de 12/12/2026 — P164: no Freenet v0.2.177, `service report` envia apenas após confirmação ou `--yes`; o resumo não detalha todos os campos solicitados (inclui todos os contratos hospedados, IDs de peers conectados, `client_id` e contagens). O destino customizado pode ser HTTP; sem envio, teste ou acesso ao servidor observados. [Relatório](../analysis/A00-P164-FREENET-DIAGNOSTIC-REPORT-PRIVACY-CONSENT-REVIEW-2026-12-12.md).

Atualização de 12/12/2026 — P165: a issue upstream #12 relata abort de IO Safety em `Batch::send` no `rustables 0.8.7`; a MR !23 removeu o fechamento manual do FD. A fonte do `0.8.8` pinado pelo FIPS não contém o helper nem a chamada de fechamento; sem teste/runtime, e P148 permanece um bloqueio distinto. [Relatório](../analysis/A00-P165-RUSTABLES-IO-SAFETY-DOUBLE-CLOSE-PIN-REVIEW-2026-12-12.md).

Atualização de 11/12/2026: [A00-P12-VEILID-PEER-AUTH-BOOTSTRAP](../analysis/A00-P12-VEILID-PEER-AUTH-BOOTSTRAP-2026-12-11.md) rastreia assinatura de peer info e envelope, validação do remetente RPC e confiança inicial de bootstrap. A lista vazia de chaves de bootstrap permite registros sem autenticação do emissor; sem notas ou adoção.

Atualização de 11/12/2026: [A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP](../analysis/A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md) relaciona esses achados com os requisitos normativos; nenhum candidato demonstrou sozinho a pilha completa e a matriz continua N/D.

## Evidência documental consultada
- https://github.com/jmcorgan/fips — descrição de rede Rust e transportes.
- https://github.com/freenet/freenet-core — plataforma P2P para serviços.
- https://freenet.org/build/manual/components/overview/ — arquitetura do núcleo.
- https://veilid.com/documentation/ e https://veilid.com/documentation/networking/ — framework e nós.
- https://github.com/pubky/pkarr e https://pubky.org/pkarr/ — registros assinados por chave.
- https://github.com/markqvist/Reticulum — implementação de referência Python.
- https://github.com/holochain/holochain — framework Rust.
- https://github.com/veilnetwork/veil — overlay anunciado em Rust.

A consulta documental não substitui leitura de código, análise de licença ou teste. Não inferir datas de release, capacidades ou segurança a partir de snippets. Demais links são candidatos herdados do levantamento anterior.

Atualização de 11/12/2026: P14 [mapeia identidade, autenticação de peers e bootstrap em FIPS, Freenet e rust-libp2p](../analysis/A00-P14-IDENTITY-AUTH-FIPS-FREENET-LIBP2P-2026-12-11.md); plaintext no libp2p não prova posse de chave nem cifra o canal, e gateway nativo Freenet admite identidade autoapresentada. Sem nota ou adoção.

Atualização de 11/12/2026: P15 [revisa control socket e API local](../analysis/A00-P15-LOCAL-CONTROL-REVIEW-2026-12-11.md): no FIPS o socket Unix usa grupo/permissões, Windows aceita qualquer usuário local; Freenet usa loopback e hosted mode com token; rust-libp2p delega IPC ao aplicativo. Sem nota.
Atualização de 11/12/2026: P16 [analisa identidade de serviço e autorização](../analysis/A00-P16-SERVICE-IDENTITY-AUTH-REVIEW-2026-12-11.md): acl FIPS opera sobre peer; Freenet demonstra grant local por aplicação, revogável; rust-libp2p delega política ao consumidor. Sem nota ou adoção.

Atualização de 11/12/2026: P17 [revisa nomes assinados e endpoints PKARR](../analysis/A00-P17-PKARR-SIGNED-NAMES-REVIEW-2026-12-11.md): chave Ed25519 como TLD e registros DNS assinados; TTL/cache e resolução via DHT/relays. Nomes humanos globais, grants por operação, recuperação de chave e operação de relays não avaliados. Sem nota ou adoção.

Atualização de 11/12/2026: P18 [confere licença e empacotamento dos crates PKARR](../analysis/A00-P18-PKARR-LICENSE-PACKAGING-REVIEW-2026-12-11.md): `pkarr 9.0.0` e `pkarr-relay 3.0.0` declaram MIT e os `.crate` publicados contêm `LICENSE` regular. Grafo transitivo e avisos por arquivo ainda não analisados; sem nota ou adoção.

Atualização de 11/12/2026: P19 [rastreia a autenticação TLS de endpoint PKARR](../analysis/A00-P19-PKARR-TLS-ENDPOINT-AUTH-REVIEW-2026-12-11.md): feature RPK opcional vincula a chave do servidor aos registros HTTPS/SVCB assinados. Autentica somente o servidor e não cobre autorização; ciclo de chave, cliente bilateral e runtime permanecem sem prova. Sem nota ou adoção.

Atualização de 11/12/2026: P20 [examina armazenamento da chave PKARR](../analysis/A00-P20-PKARR-KEY-STORAGE-REVIEW-2026-12-11.md): arquivo hexadecimal sem criptografia, `0600` posterior à gravação em Unix, sem setter ACL Windows; os manifests diretos não mostram `zeroize` explícito. Feature unificada, persistência segura, rotação e recuperação não foram demonstradas. Sem nota ou adoção.

Atualização de 11/12/2026: P21 [confere a feature efetiva `zeroize` no perfil PKARR `full`](../analysis/A00-P21-PKARR-ZEROIZE-FEATURE-REVIEW-2026-12-11.md): a árvore do crate publicado mostra `ed25519-dalek 3.0.0` sem `zeroize`; não foi resolvido o workspace completo com todos os membros/targets. Sem nota ou adoção.

Atualização de 11/12/2026: P22 [avalia rotação e revogação de identidade PKARR](../analysis/A00-P22-PKARR-KEY-ROTATION-REVOCATION-REVIEW-2026-12-11.md): TTL local não revoga dados na DHT, uma nova chave cria outro TLD e encadeamento de endpoint não transfere identidade. Sem nota ou adoção.

Atualização de 11/12/2026: [P23 confere a prontidão do gate A00](../analysis/A00-P23-GATE-READINESS-REVIEW-2026-12-11.md): evidencia as saídas concluídas, parciais e pendentes; prioriza concluir as fichas de FIPS, rust-libp2p e Freenet sem misturar papéis. O gate permanece PENDENTE.

Atualização de 11/12/2026: existem fichas parciais estruturadas para [FIPS](FICHA-FIPS.md), [rust-libp2p](FICHA-RUST-LIBP2P.md) e [Freenet](FICHA-FREENET.md). Elas consolidam evidência já revisada; build, testes negativos, interop, benchmarks, SBOM abrangente, notas e revisão humana ainda não estão concluídos.

Atualização de 11/12/2026: [P25 registra três snapshots CycloneDX](../analysis/A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md) de FIPS, Freenet e rust-libp2p para alvo Linux, coletados no host Windows. Esses artefatos não têm gerador versionado/reprodutível byte a byte; P217 cobre apenas o perfil Freenet nativo Linux. Escopo é parcial, sem notas ou adoção.

Atualização de 11/12/2026: [P26 revisa atualização e telemetria](../analysis/A00-P26-UPDATE-TELEMETRY-2026-12-11.md). Freenet consulta GitHub e envia telemetria por HTTP externo por padrão; FIPS usa consulta local de métricas; rust-libp2p delega update/exportação ao consumidor. Sem pontuação ou adoção.

Atualização de 11/12/2026: [P27 fez a pré-revisão de build/install](../analysis/A00-P27-BUILD-INSTALL-SCRIPT-REVIEW-2026-12-11.md). Foram catalogados 44/56/28 alvos `custom-build`; scripts transitivos não foram revisados. O bootstrap shell Freenet pode prosseguir sem validar Ed25519 se OpenSSL 3 faltar; sem build ou instalação.

Atualização de 11/12/2026: [P28 triou os alvos transitivos de build](../analysis/A00-P28-BUILD-SCRIPT-STATIC-SCREEN-2026-12-11.md) e destacou requisitos de CMake, C, Bindgen/libclang e pkg-config. Busca heurística, sem revisão individual ou execução.

Atualização de 11/12/2026: [P29 leu oito crates de build prioritárias](../analysis/A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md) e confirmou pré-requisitos e escolhas condicionais de ferramentas nativas. Cobertura incompleta; sem build, pontuação ou adoção.

Atualização de 11/12/2026: [P30 revisa workflows selecionados nos SHAs fixados](../analysis/A00-P30-CI-WORKFLOW-REVIEW-2026-12-11.md): a definição de CI e release sugere controles diferentes por projeto, mas actions, secrets, políticas externas e resultados reais continuam sem auditoria completa. Sem nota ou adoção.

Atualização de 11/12/2026: [P31 rastreia a assinatura Freenet](../analysis/A00-P31-RELEASE-SIGNING-BOUNDARY-2026-12-11.md): o release por tag compila antes de carregar segredos; o fluxo manual os expõe ao `cargo build` enquanto assina apenas fixtures. Branches protegidos e configuração real de acesso ainda precisam de revisão humana.

Atualização de 11/12/2026: [P32 triou aquisição de fontes nos scripts transitivos](../analysis/A00-P32-BUILD-SCRIPT-NETWORK-SCREEN-2026-12-11.md): não foram encontrados downloads/rede diretos nos scripts dos três perfis. O resultado é heurístico e não cobre wrappers ou programas externos.

Atualização de 11/12/2026: [P33 revisa o subprocesso do ramo Windows de `tun`](../analysis/A00-P33-WINDOWS-BUILD-SUBPROCESS-REVIEW-2026-12-11.md): `cargo metadata` filho não fixa modo offline/lock, mas o FIPS declara `tun` apenas em Unix. Sem execução, nota ou adoção.

Atualização de 11/12/2026: [P34 inventaria subprocessos nos três perfis Linux](../analysis/A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md), após cruzar 128 scripts com as árvores P25. Caminhos externos e offline não foram executados ou comprovados; sem nota ou adoção.

Atualização de 11/12/2026: [P35 documenta a matriz host/alvo e a bancada proposta](../analysis/A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md): Linux x86_64 é o primeiro perfil comum, com ARM64 e demais alvos separados. Política de isolamento planejada; sem build, nota ou adoção.

Atualização de 11/12/2026: [P36 revisa os auxiliares nativos de AWS-LC e jemalloc](../analysis/A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md): AWS_LC_SYS_NO_PREGENERATED_SRC habilita uma rota Go/Perl condicional; jemalloc grava em OUT_DIR e aceita testes via variável de ambiente. Egress, toolchain efetiva e limites transitivos continuam sem verificação; sem nota ou adoção.

Atualização de 11/12/2026: [P37 revisa os geradores Go/Perl do AWS-LC](../analysis/A00-P37-AWSLC-GENERATOR-REVIEW-2026-12-11.md): o Go usa entrada .errordata local e a saída vai à árvore CMake; a triagem de 75 arquivos Perl não encontrou marcadores de rede/processo no código pesquisado. O caminho é condicional e nada foi executado.

Atualização de 11/12/2026: [P38 examina unsafe/FFI no rust-libp2p](../analysis/A00-P38-RUST-LIBP2P-UNSAFE-FFI-REVIEW-2026-12-11.md): no checkout fixado, os extern C encontrados ficam em WebSys/WASM; a ocorrência unsafe está em benchmark. O código próprio do perfil Linux noise,quic não mostrou blocos unsafe; dependências transitivas não foram auditadas.

Atualização de 11/12/2026: [P39 mapeia as rotas FFI transitivas do rust-libp2p](../analysis/A00-P39-RUST-LIBP2P-TRANSITIVE-FFI-MAP-2026-12-11.md): Noise usa snow/ring; QUIC combina ring e rustls/AWS-LC. Os bindings e contratos C ainda não foram revisados por função; sem nota ou adoção.
Atualização de 11/12/2026: [P40 segue os caminhos criptográficos](../analysis/A00-P40-RUST-LIBP2P-CRYPTO-CALLPATHS-2026-12-11.md): confirma configuração AWS-LC em rustls/QUIC, Ring em Noise e no HMAC de stateless reset. A configuração `KeyLogFile` pode gravar segredos sob `SSLKEYLOGFILE`; sem classificação de vulnerabilidade, execução, nota ou adoção.
Atualização de 11/12/2026: [P41 rastreia os primitives Noise](../analysis/A00-P41-RUST-LIBP2P-NOISE-PRIMITIVES-2026-12-11.md): o padrão XX/SHA256/ChaChaPoly tem implementações no `RingResolver`; `rand 0.10.3` parte de `ThreadRng`/`SysRng`. O array DH `ss` não recebe zeroização explícita após cópia, ponto estático de higiene a revisar, sem nota ou adoção.
Atualização de 11/12/2026: [P42 examina a limpeza do Snow](../analysis/A00-P42-SNOW-NOISE-SECRET-CLEANUP-2026-12-11.md): Snow 0.10.0 não declara `zeroize`; resultado DH, temporários HKDF e chaining key não têm limpeza explícita nos trechos revistos. Questão de higiene, sem prova de recuperação de memória, nota ou decisão de adoção.
Atualização de 11/12/2026: [P43 examina a chave Noise no Ring](../analysis/A00-P43-RING-NOISE-KEY-CLEANUP-2026-12-11.md): os tipos ChaChaPoly Rust revisados armazenam chave em array clonável e não mostram `Drop`/zeroização explícitos. Lacuna de higiene estática, sem prova de recuperação, nota ou adoção.
Atualização de 11/12/2026: [P44 detalha a ACL de ingresso do FIPS](../analysis/A00-P44-FIPS-ACL-INGRESS-REVIEW-2026-12-11.md): default-allow é intencional; modo estrito exige `ALL` em `peers.deny`; primeira carga ilegível publica ACL vazia, e dials estáticos começam antes do retry pelo rx tick. Testes `Node` fazem reload explícito e não cobrem a sequência de startup; sem execução, nota ou adoção.
Atualização de 11/12/2026: [P45 aprofunda os app grants do Freenet](../analysis/A00-P45-FREENET-APP-GRANT-LIFECYCLE-REVIEW-2026-12-11.md): credencial bearer aleatória, hash persistido, consentimento/revogação locais; grant sem TTL no caminho revisto, sem isolamento entre processos do mesmo usuário. Operação já encaminhada durante revoke permanece sem teste; sem execução, nota ou adoção.
Atualização de 11/12/2026: [P46 examina os limites WASM do Freenet](../analysis/A00-P46-FREENET-WASM-EXECUTION-BOUNDS-REVIEW-2026-12-11.md): Wasmtime limita guest e memória por instância, mas o backstop não pode encerrar uma chamada host síncrona não retornável; falha do ticker e memória concorrente agregada exigem validação. Sem execução, nota ou adoção.
Atualização de 11/12/2026: [P47 mapeia imports host e permissões](../analysis/A00-P47-FREENET-WASM-HOST-API-PERMISSION-REVIEW-2026-12-11.md): gates por instância, delegate e usuário protegem operações host; leitura local de estado não aplica filtro de origem explícito, e relógio/aleatoriedade continuam disponíveis. Confidencialidade de estado e determinismo dependem de política ainda não definida; sem execução, nota ou adoção.

Atualização de 11/12/2026: [P48 cruza estado e determinismo com a norma do Ideal Mesh](../analysis/A00-P48-IDEMESH-FREENET-STATE-DETERMINISM-CROSSWALK-2026-12-11.md): o Freenet documenta contrato replicado sem relógio e delegate privado com relógio; a leitura de estado compartilhado não prova confidencialidade. Aleatoriedade host, classificação de dados e grants granulares seguem como decisões A00. Sem execução ou adoção.

Atualização de 11/12/2026: [P49 rastreia o RNG host WASM do Freenet](../analysis/A00-P49-FREENET-WASM-RNG-DETERMINISM-REVIEW-2026-12-11.md): `freenet_rand` chama `rand::rng()` sem seed por contrato; não foi localizado validador de determinismo equivalente ao do relógio nos caminhos consultados. Risco de divergência condicional ao uso em transição replicada; sem execução ou adoção.

Atualização de 11/12/2026: [P50 confirma a confidencialidade do estado de contrato](../analysis/A00-P50-FREENET-CONTRACT-STATE-CONFIDENTIALITY-REVIEW-2026-12-11.md): o whitepaper define estado de contrato como público e replicado; delegates mantêm segredos privados locais. O getter sem ACL é coerente com esse modelo; aplicações devem cifrar dados privados antes de replicá-los. O padrão cross-device privado ainda não está implementado. Sem adoção.

Atualização de 11/12/2026: [P51 verifica E2EE no River](../analysis/A00-P51-RIVER-PRIVATE-ROOM-E2EE-IMPLEMENTATION-REVIEW-2026-12-11.md): o cliente cifra corpos com AES-256-GCM antes do outbox e o proprietário distribui segredos por X25519 + ML-KEM-1024 e blobs assinados. Metadados permanecem públicos, a forward secrecy tem granularidade menor que ratchets por mensagem e custódia local ainda precisa de revisão. Evidência de viabilidade, sem adoção.

Atualização de 11/12/2026: [P52 qualifica a admissão E2EE do River](../analysis/A00-P52-RIVER-PRIVATE-ROOM-STATE-ADMISSION-REVIEW-2026-12-11.md): merges em salas existentes removem corpos públicos não-evento, mas `validate_state` não aplica esse predicado; Freenet pode persistir diretamente o estado de um contrato novo após validar. A UI normal revisada cifra texto e só acrescenta evento público nos PUTs de convite; não reaplica o predicado a estado adulterado. Lacuna condicionada a estado completo assinado por identidade autorizada; sem reprodução em runtime ou adoção.

Atualização de 11/12/2026: [P53 revisa o ciclo de vida de chaves no FIPS](../analysis/A00-P53-FIPS-IDENTITY-KEY-LIFECYCLE-REVIEW-2026-12-11.md): o nsec é mantido em texto em arquivo ou YAML; gravação Unix tem modo `0600`/`O_NOFOLLOW`, serviço Windows restringe a pasta padrão e NixOS permite leitura do YAML ao grupo `fips` se o segredo for configurado ali. O upstream reconhece cópias residuais em memória. Sem teste, exploração confirmada, nota ou adoção.

Atualização de 11/12/2026: [P54 revisa a vinculação do transcript Noise no FIPS](../analysis/A00-P54-FIPS-NOISE-TRANSCRIPT-BINDING-REVIEW-2026-12-11.md): as rotinas de handshake usam AAD vazio, divergindo da especificação Noise e impedindo presumir interop com peers conformes. O hash continua sendo usado como epoch local do mecanismo de confirmação de entrega; não foi demonstrada exploração ou bypass. Sem execução, nota ou adoção.

Atualização de 11/12/2026: [P55 revisa `unsafe`/FFI Darwin do FIPS](../analysis/A00-P55-FIPS-UNSAFE-FFI-DARWIN-REVIEW-2026-12-11.md): `recvmsg_x` usa interface privada do XNU; a declaração `*const` não expressa que o kernel preenche `msg_datalen`, e o retorno de um dos wrappers não é limitado antes da indexação. Contrato/robustez a corrigir ou justificar; sem falha, exploração, nota ou adoção demonstrada.

Atualização de 11/12/2026: [P56 segue os wrappers criptográficos do FIPS](../analysis/A00-P56-FIPS-CRYPTO-FFI-DISPATCH-REVIEW-2026-12-11.md): o ECDH personalizado escreve 64 bytes no buffer de 64 bytes; o comentário de dispatch menciona AVX-512, ausente no Ring 0.17.14 fixado. Divergência documental, sem vulnerabilidade confirmada; sem build, link, testes ou adoção.

Atualização de 11/12/2026: [P57 examina `rustables 0.8.8` no gateway FIPS](../analysis/A00-P57-FIPS-RUSTABLES-NETLINK-ALIGNMENT-REVIEW-2026-12-11.md): os offsets Netlink são arredondados, mas o writer e parser reinterpretam buffers de bytes como estruturas C sem checar a base. Risco condicional de UB sob alocador sem over-alignment; não reproduzido no FIPS e sem evidência de exploração remota.

Atualização de 11/12/2026: [P58 revisa `FD_SETSIZE` no reader TUN macOS/FreeBSD](../analysis/A00-P58-FIPS-TUN-FD-SETSIZE-REVIEW-2026-12-11.md): `FD_SET` não é precedido por validação de descritores abaixo de 1024; `libc 0.2.189` indexa um array Rust fixo e pode causar panic, levando à saída do child TUN. Condição depende dos FDs atribuídos pelo SO; sem reprodução, corrupção de memória ou gatilho remoto demonstrados.

Atualização de 11/12/2026: [P59 segue pacotes de sessão até a fila TUN](../analysis/A00-P59-FIPS-MESH-TO-TUN-QUEUE-REVIEW-2026-12-11.md): após sessão FSP estabelecida e decrypt autenticado, `DataPacket` chega a `TunTx`, respaldado por `std::sync::mpsc::channel()` sem capacidade máxima. Peer autenticado que produza mais rápido que o consumo pode causar crescimento de memória; o buffer configurável existente limita apenas TUN→Node. Sem reprodução ou avaliação dos limites transitivos.

Atualização de 11/12/2026: [P60 revisa o MTU no ingresso mesh→TUN](../analysis/A00-P60-FIPS-TUN-INGRESS-MTU-REVIEW-2026-12-11.md): o cast do payload IPv6 não trunca no caminho TCP examinado; já o writer não compara pacotes recebidos ao `tun.mtu` local. MTUs independentes permitem pacote autenticado acima do TUN local; rejeição/descarte depende do SO. Sem runtime.

Atualização de 11/12/2026: [P61 compara MTUs de entrada UDP/Ethernet](../analysis/A00-P61-FIPS-DATAGRAM-INGRESS-MTU-REVIEW-2026-12-11.md): os senders aplicam `mtu`, mas os readers usam buffer com 100 bytes extras e não impõem o limite configurado. O framing FMP comum verifica consistência, não MTU; combinado a P60, a condição de pacote acima do TUN também pode ocorrer nesses transports. Sem validação de runtime ou do limite de SO/interface.

Atualização de 11/12/2026: [P62 verifica MMP/ECN e backpressure](../analysis/A00-P62-FIPS-MMP-INGRESS-BACKPRESSURE-REVIEW-2026-12-11.md): MMP mede e relata, ECN marca congestionamento e os rate limits encontrados cobrem handshake/abertura de sessão. Não foi encontrada cota local de `DataPacket` autenticado nem backpressure para a fila mesh→TUN de P59; risco segue condicional e sem reprodução.

Atualização de 11/12/2026: [P63 examina o retorno do decrypt worker](../analysis/A00-P63-FIPS-DECRYPT-FALLBACK-QUEUE-REVIEW-2026-12-11.md): plaintext autenticado leva `Vec<u8>` ao canal Tokio sem limite; [P86](../analysis/A00-P86-FIPS-DECRYPT-FAILURE-QUEUE-PREAUTH-REVIEW-2026-12-11.md) corrige o escopo porque falhas AEAD também enviam relatórios pequenos após lookup de índice, sob precondições UDP/TCP inbound. Sem reprodução ou medição.

Atualização de 11/12/2026: [P64 segue a fila transport→Node](../analysis/A00-P64-FIPS-TRANSPORT-INGRESS-QUEUE-REVIEW-2026-12-11.md): o canal é bounded por mensagens, default 1024, e os readers aguardam capacidade. O tamanho não é validado; zero ou valor acima do máximo Tokio pode causar panic no start. Sem medição do comportamento dos transports sob saturação.

Atualização de 11/12/2026: [P65 amplia a revisão aos canais configuráveis](../analysis/A00-P65-FIPS-CONFIGURABLE-CHANNELS-REVIEW-2026-12-11.md): `packet_channel`, `tun_channel` e `dns_channel` são passados a `tokio::mpsc::channel` sem validação de capacidade. Defaults 1024/1024/64; pressão faz os produtores esperar/bloquear, mas o orçamento é por mensagens, não por bytes.

Atualização de 11/12/2026: [P66 segue os senders TCP sob saturação](../analysis/A00-P66-FIPS-TCP-SENDER-RETENTION-REVIEW-2026-12-11.md): cada reader bloqueado pode reter um frame além dos slots do canal; o timeout de leitura não cobre o send. O cap inbound padrão é 256 por instância e não é orçamento agregado em bytes.

Atualização de 11/12/2026: [P67 estima o orçamento nominal dos sockets TCP](../analysis/A00-P67-FIPS-TCP-SOCKET-BUFFER-BUDGET-REVIEW-2026-12-11.md): receive/send pedem 2 MiB cada por socket; 256 conexões somam 1 GiB de limites solicitados em uma instância. O SO aplica seus próprios limites; não houve medição. Valores `usize` também chegam a setters que narrow-cast para `c_int`.

Atualização de 11/12/2026: [P68 segue buffers por peer em UDP](../analysis/A00-P68-FIPS-UDP-PEER-SOCKET-BUFFER-BUDGET-REVIEW-2026-12-11.md): o fast path default abre socket conectado por peer e replica os buffers 2 MiB; 128 peers mais o socket wildcard somam 516 MiB nos valores passados aos setters, sem representar teto efetivo ou memória real. Os setters conectados são best-effort sem readback; BPF macOS ignora os knobs Ethernet.

Atualização de 11/12/2026: [P69 segue o ciclo de vida dos drains UDP](../analysis/A00-P69-FIPS-UDP-PEER-DRAIN-LIFECYCLE-REVIEW-2026-12-11.md): 50 KiB de buffers de payload por thread (6,25 MiB em 128 peers). Sob backpressure, `blocking_send` não é interrompido pelo stop via self-pipe; cleanup aguarda capacidade no canal ou fechamento, sem confirmação de vazamento permanente.

Atualização de 11/12/2026: [P70 compara os buffers dos caminhos UDP](../analysis/A00-P70-FIPS-CONNECTED-UDP-TRUNCATION-REVIEW-2026-12-11.md): wildcard usa `mtu + 100`, fast path conectado usa 1600 bytes fixos e não consulta `MSG_TRUNC`. A diferença pode ampliar a folga no default ou truncar datagramas com MTU maior; efeito no SO não foi testado.

Atualização de 11/12/2026: [P71 revisa MTU no envio por worker UDP](../analysis/A00-P71-FIPS-UDP-WORKER-MTU-REVIEW-2026-12-11.md): no Unix, o caminho FMP envia pelo descritor raw sem a guarda `send_async` e retorna sucesso ao chamador antes do syscall. Uma falha posterior não aciona o sinal de MTU previsto para o forwarding; efeito de rede segue sem reprodução.

Atualização de 11/12/2026: [P72 compara MTU local e MTU de rota na API nativa](../analysis/A00-P72-FIPS-NATIVE-API-PATH-MTU-REVIEW-2026-12-11.md): `max_payload` é fixado por flow a partir do MTU dos transports locais; o caminho TUN também verifica a estimativa PMTU por sessão, mas o envio nativo e seu flush pendente não a consultam. Efeito em rede não reproduzido.

Atualização de 11/12/2026: [P73 revisa backpressure do encrypt worker Linux](../analysis/A00-P73-FIPS-LINUX-ENCRYPT-WORKER-BACKPRESSURE-REVIEW-2026-12-11.md): Linux ignora `drop_on_backpressure` e o retorno do pacer; se retry de `sendmmsg` persiste até encher a fila bounded por worker, o dispatch síncrono pode pausar o RX. Duração/impacto não reproduzidos.

Atualização de 11/12/2026: [P74 revisa o retry `WouldBlock` no macOS](../analysis/A00-P74-FIPS-MACOS-WOULDBLOCK-RETRY-REVIEW-2026-12-11.md): o pacer reinicia os contadores e retorna `false` nesse erro, portanto `drop_after` não encerra o envio individual que permanece recebendo `WouldBlock`. Efeito/duração em runtime não reproduzidos.

Atualização de 11/12/2026: [P75 revisa envio UDP no fallback Windows](../analysis/A00-P75-FIPS-WINDOWS-UDP-ASYNC-SEND-RX-WAIT-REVIEW-2026-12-11.md): o caminho inline aguarda `send_to` dentro do processamento RX; se o socket não estiver pronto, os outros branches desse loop ficam sem avançar até o await terminar. Sem runtime.

Atualização de 11/12/2026: [P76 revisa limites da API nativa](../analysis/A00-P76-FIPS-NATIVE-API-RESOURCE-LIMITS-REVIEW-2026-12-11.md): `pending_per_flow` tem teto, mas `backlog` e `max_flows` não; `backlog` dimensiona canal Tokio e buffers de socket, e valor extremo pode causar panic na task local de `listen`. Defaults não afetados; sem runtime.

Atualização de 11/12/2026: [P77 revisa comandos da API nativa](../analysis/A00-P77-FIPS-NATIVE-API-COMMAND-PROTOCOL-REVIEW-2026-12-11.md): leitor limita linha a 8 KiB, comandos usam campos tipados e portas reservadas são recusadas; o gate de debug protege handlers node-wide e vem desligado. Nenhum bypass foi identificado no escopo estático.

Atualização de 11/12/2026: [P78 revisa admissão de conexões da API nativa](../analysis/A00-P78-FIPS-NATIVE-API-CONNECTION-ADMISSION-REVIEW-2026-12-11.md): cada conexão aceita ganha task sem limite de concorrência ou inatividade; `backlog`/`max_flows` contam flows. Condição local, API desativada por padrão; sem runtime.

Atualização de 11/12/2026: [P79 revisa ordem de replies/FD](../analysis/A00-P79-FIPS-NATIVE-API-FD-REPLY-ORDER-REVIEW-2026-12-11.md): o servidor solta o FD da reply anterior ao receber o próximo comando e confia que o cliente já leu a reply. A biblioteca cliente serializa; pipeline raw pode ameaçar o flow no macOS, sem reprodução.

Atualização de 11/12/2026: [P80 revisa lifecycle de shutdown da API nativa](../analysis/A00-P80-FIPS-NATIVE-API-SHUTDOWN-LIFECYCLE-REVIEW-2026-12-11.md): o accept loop é task detached sem cancelamento/handle supervisionado; com o runtime vivo após o Node parar, pode manter o socket e bloquear rebind. API opt-in; sem runtime.

Atualização de 11/12/2026: [P81 revisa restart do registry nativo](../analysis/A00-P81-FIPS-NATIVE-REGISTRY-RESTART-REVIEW-2026-12-11.md): o mesmo Node pode iniciar após `Stopped`, mas o registry não é limpo; listener/flow antigo pode continuar reservando porta. Efeito de sink antigo não demonstrado; sem runtime.

Atualização de 11/12/2026: [P82 revisa a replay window em ARM 32-bit](../analysis/A00-P82-FIPS-REPLAY-WINDOW-32BIT-REVIEW-2026-12-11.md): `u64` narrowing antes do limite de 2048 pode aliasar um counter expirado para dentro da janela. Workflow declara cross-check armv7 e script local permite Cortex-A7; peer autenticado necessário, sem build, artefato ou resultado do CI verificados.

Atualização de 11/12/2026: [P83 verifica o alcance sob rekey FSP](../analysis/A00-P83-FIPS-REPLAY-WINDOW-REKEY-REACHABILITY-REVIEW-2026-12-11.md): defaults rekeyam por idade ou mensagens enviadas localmente; o contador recebido não aciona o gatilho de mensagens. Limites configuráveis sem máximo reduzem a garantia de rotação, sem teto rígido sobre counter inbound.

Atualização de 11/12/2026: [P84 corrige o escopo FMP/FSP e verifica o decrypt worker](../analysis/A00-P84-FIPS-REPLAY-WINDOW-LAYER-OWNERSHIP-REVIEW-2026-12-11.md): ambos os headers levam counters `u64` à `ReplayWindow` comum. No Unix o worker tem uma autoridade serial por sessão FMP; o decrypt FSP permanece no RX. O rekey FMP também usa counter enviado localmente.

Atualização de 11/12/2026: [P85 verifica o retry de registro do decrypt worker](../analysis/A00-P85-FIPS-DECRYPT-WORKER-REGISTRATION-RETRY-REVIEW-2026-12-11.md): se `RegisterSession` encontra a fila cheia, a sessão segue no decrypt inline; os pacotes seguintes não repetem a tentativa para a mesma chave, apesar do log dizer que haverá retry. Sem impacto de desempenho medido.

Atualização de 11/12/2026: [P86 revisa eventos de falha pré-autenticação](../analysis/A00-P86-FIPS-DECRYPT-FAILURE-QUEUE-PREAUTH-REVIEW-2026-12-11.md): frame UDP/TCP inbound com receiver index ativo pode chegar ao worker antes da AEAD e gerar `DecryptFailure` no canal unbounded. Possível pressão de CPU/fila com índice conhecido e volume sustentado; o contador de falhas só gera aviso, não remove o peer. Sem reprodução ou medição.

Atualização de 11/12/2026: [P87 verifica a limpeza TCP após link-dead](../analysis/A00-P87-FIPS-OUTBOUND-TCP-LIVENESS-CLEANUP-REVIEW-2026-12-11.md): link-dead, Disconnect remoto e restart autenticado removem o peer sem fechar a conexão TCP outbound; o reader não tem deadline e o pool pode manter/reutilizar o socket. Retenção condicionada a conexão TCP aberta, política de retry e comportamento do SO; sem reprodução.
Atualização de 11/12/2026: [P88 revisa limites de recursos no rust-libp2p](../analysis/A00-P88-RUST-LIBP2P-RESOURCE-ADMISSION-LIMITS-REVIEW-2026-12-11.md): cotas `ConnectionLimits` são `None` por default e precisam ser compostas; o guard de memória também é opcional, baseado em amostra com falha aberta, sem reserva ou evicção. P25 Noise+QUIC não ativa essa feature. Sem medição, gate A00 pendente.

Atualização de 11/12/2026: [P89 revisa payloads da telemetria Freenet](../analysis/A00-P89-FREENET-TELEMETRY-PAYLOAD-REVIEW-2026-12-11.md): amostras contêm identificadores de contrato/transação, chaves e endereços de pares no endpoint HTTP padrão. Inventário completo e decisões sobre TLS, minimização e consentimento continuam pendentes; sem runtime, nota ou adoção.

Atualização de 11/12/2026: [P90 revisa origem e instalação do updater Freenet](../analysis/A00-P90-FREENET-UPDATER-ARTIFACT-INSTALL-REVIEW-2026-12-11.md): tag e hosts de assets são validados, o manifest é assinado, o checksum e a versão são conferidos antes da troca. Unix usa rename atômico; Windows move o binário anterior e tenta restaurá-lo se a instalação falhar. Crash-loop é best-effort e `.app` macOS não tem o mesmo rollback. Sem runtime ou adoção.

Atualização de 11/12/2026: [P91 revisa a confiança dos artefatos de release FIPS](../analysis/A00-P91-FIPS-RELEASE-ARTIFACT-TRUST-REVIEW-2026-12-11.md): checksums acompanham os assets GitHub sem assinatura independente localizada; macOS/FreeBSD validam o handoff da CI. OpenWrt publica evento NIP-94 assinado com URL/hash, separado dos pacotes `.ipk`/`.apk` unsigned; a chave pode ser efêmera. Sem release real, runtime, nota ou adoção.

Atualização de 11/12/2026: [P92 revisa origem e publicação AUR do FIPS](../analysis/A00-P92-FIPS-AUR-SOURCE-AND-PUBLISH-REVIEW-2026-12-11.md): o release compara SHA da tag ao commit de build/lint, aguarda todos os workflows de pacote e grava BLAKE2 do tarball. A tag não é revalidada depois da espera antes desse download; `fips-git` é móvel e o dispatch não restringe explicitamente o branch. Condições externas de tags, secrets e permissões não foram verificadas.

Atualização de 12/12/2026: [P93 revisa o flake NixOS FIPS](../analysis/A00-P93-FIPS-NIXOS-FLAKE-SOURCE-REVIEW-2026-12-12.md): upstream fixa toolchain e inputs de build; o exemplo genérico usa `github:jmcorgan/fips` sem referência, enquanto as notas de `v0.5.3` recomendam `github:jmcorgan/fips/v0.5.3` e atualizar o lock consumidor. `doCheck = false`, e a cobertura documentada testa instalação apenas para `.deb`. Nenhum Nix foi executado.

Atualização de 12/12/2026: [P94 revisa a publicação crates.io do FIPS](../analysis/A00-P94-FIPS-CRATES-IO-PUBLICATION-REVIEW-2026-12-12.md): a execução pública de `v0.5.3` passou no SHA auditado e o `.crate` do artefato Actions coincide com o archive do crates.io. O workflow não automatiza essa comparação em futuras releases. Token e regras externas do ambiente não foram vistos; nenhum workflow foi acionado nesta análise.

Atualização de 12/12/2026: [P95 revisa a precedência da telemetria Freenet](../analysis/A00-P95-FREENET-TELEMETRY-CONFIG-PRECEDENCE-REVIEW-2026-12-12.md): `false` no arquivo impede reativação por `true` explícito na CLI/env, enquanto `false` recebido pela CLI/env também permanece efetivo. Assimetria conservadora, sem evidência de coleta após opt-out; sem runtime ou adoção.

Atualização de 12/12/2026: [P96 revisa métricas periódicas de recursos Freenet](../analysis/A00-P96-FREENET-RESOURCE-TELEMETRY-REVIEW-2026-12-12.md): `resource_utilization` associa ao `peer_id` RSS/limite, CPU, bytes acumulados, caminhos QUIC e contadores agregados sobre falhas e incompatibilidade de KEK; sem conteúdo de segredo ou ID de delegate nos campos revisados. Collector não verificado; sem runtime, nota ou adoção.

Atualização de 12/12/2026: [P97 revisa IDs de contrato em agregados Freenet](../analysis/A00-P97-FREENET-PER-CONTRACT-TELEMETRY-REVIEW-2026-12-12.md): `broadcast_payload_mix` e `outbound_message_mix` associam IDs de contratos e contagens de bytes/envios ou divergências ao `peer_id`, em janelas de aproximadamente um minuto. O catálogo de eventos não fecha todos os esquemas; collector não verificado, sem runtime, nota ou adoção.

Atualização de 12/12/2026: [P98 revisa eventos de expiração de interesses Freenet](../analysis/A00-P98-FREENET-INTEREST-EXPIRATION-TELEMETRY-REVIEW-2026-12-12.md): cada `interest_expired` associa contrato e peer no corpo, mas não recebe `peer_id` local no envelope; permanece operacional e sujeito ao limite de 10/s. O snapshot adjacente só envia contagens agregadas; sem runtime, nota ou adoção.

Atualização de 12/12/2026: [P99 revisa o probe DNS externo Freenet](../analysis/A00-P99-FREENET-REFERENCE-PING-PRIVACY-REVIEW-2026-12-12.md): se habilitado, envia consulta UDP fixa a `1.1.1.1:53` a cada segundo e atribui rollups de RTT ao `peer_id`; a flag é opt-in por padrão, mas `true` no arquivo vence `false` explícito via CLI/env. Configurações reais de gateways e collector não verificadas; sem tráfego, nota ou adoção.

Atualização de 12/12/2026: [P100 revisa telemetria TX de interface Freenet](../analysis/A00-P100-FREENET-INTERFACE-TRAFFIC-TELEMETRY-REVIEW-2026-12-12.md): opção `false` por padrão mede taxas de TX em todas as interfaces não-loopback e as associa ao `peer_id`. O upstream adverte que interfaces virtuais podem duplicar a contagem e que `op_tx` é limite superior em hosts com containers. `true` persistido vence `false` via CLI/env; deployment real não verificado.

Atualização de 12/12/2026: [P101 revisa o snapshot periódico de transporte Freenet](../analysis/A00-P101-FREENET-TRANSPORT-SNAPSHOT-TELEMETRY-REVIEW-2026-12-12.md): métricas agregadas e buckets de transporte são associados ao `peer_id` local, por padrão a cada 30 s (0 desativa); não encontramos IP/`SocketAddr` ou IDs de peers remotos no schema. Perfil de atividade segue inferível; acesso e retenção do collector não verificados. Gate A00 pendente.

Atualização de 12/12/2026: [P102 revisa a pipeline SDK OTel Freenet](../analysis/A00-P102-FREENET-OTEL-METRICS-EXPORTER-PRIVACY-REVIEW-2026-12-12.md): pipeline independente e off por padrão; quando ativada, associa métricas agregadas à pubkey/fingerprint do nó. Credenciais são recusadas em HTTP remoto, mas a política não impede exportação sem credenciais nesse canal. IDs de peers/contratos remotos não aparecem nos instrumentos próprios revisados; gate A00 pendente.

Atualização de 12/12/2026: [P103 registra evidência de armazenamento do coletor Freenet](../analysis/A00-P103-FREENET-TELEMETRY-COLLECTOR-STORAGE-EVIDENCE-2026-12-12.md): relatos públicos mostram `logs.jsonl` rotacionado e volumes históricos, mas não definem retenção ou acesso. Os números de julho de 2026 são majoritariamente v0.2.111 e não validam o modelo de limite do v0.2.176. Sem endpoint ou tráfego; gate A00 pendente.

Atualização de 12/12/2026: [P104 revisa acesso e retenção do dashboard Freenet](../analysis/A00-P104-FREENET-DASHBOARD-DATA-ACCESS-RETENTION-2026-12-12.md): o código fixado guarda eventos JSON completos em SQLite e define 24 h por padrão; interface pública expõe topologia, métricas e busca por contrato. Guia operacional antigo descreve ACL de grupo/SSH para logs brutos, mas retenção atual do JSONL e configuração real não foram verificadas.

Atualização de 12/12/2026: [P105 inventaria o catálogo de eventos Freenet](../analysis/A00-P105-FREENET-TELEMETRY-EVENT-CATALOG-COVERAGE-2026-12-12.md): 79 posições incluem `other`; guardas estáticas cobrem nomes de `EventKind` e chamadas standalone, mas não validam campos de `event_data` nem rejeitam tipos desconhecidos. Filtros e amostragem citados nos comentários do upstream não foram confirmados no collector implantado; gate A00 pendente.

Atualização de 12/12/2026: [P106 revisa campos dos payloads de telemetria Freenet](../analysis/A00-P106-FREENET-TELEMETRY-PAYLOAD-FIELD-REVIEW-2026-12-12.md): mapeia identificadores, endereços, dados de contrato e snapshots/rollups; `network_efficiency_v1` fica dentro de `router_snapshot`. O mapa não equivale a allowlist validada e não confirma transformações ou entrega no collector; gate A00 pendente.

Atualização de 12/12/2026: [P107 revisa a superfície de dados do dashboard Freenet](../analysis/A00-P107-FREENET-DASHBOARD-PUBLIC-PAYLOAD-REVIEW-2026-12-12.md): o servidor projeta os eventos e envia histórico/estado WebSocket com IDs completos de contrato/transação, hashes e temporização/relacionamentos derivados a toda conexão aceita. Controles no proxy/deployment não verificados; gate A00 pendente.

Atualização de 12/12/2026: [P108 inventaria fontes de deployment do dashboard Freenet](../analysis/A00-P108-FREENET-DASHBOARD-DEPLOYMENT-SOURCE-REVIEW-2026-12-12.md): os 74 caminhos do snapshot não incluem configuração de proxy/deployment; o workflow único executa CI de testes/sintaxe. Isso não determina se controles externos existem; deployment real continua sem prova.

Atualização de 12/12/2026: [P109 mapeia a superfície `unsafe`/FFI do FIPS](../analysis/A00-P109-FIPS-UNSAFE-FFI-SURFACE-INVENTORY-2026-12-12.md): busca lexical encontra 273 linhas em 37 fontes próprias; inclui testes e código condicional e não valida contratos. Sem vulnerabilidade nova confirmada; revisão completa segue pendente.

Atualização de 12/12/2026: [P110 revisa o socket Netlink próprio do gateway FIPS](../analysis/A00-P110-FIPS-GATEWAY-NETLINK-SOCKET-REVIEW-2026-12-12.md): nove usos `unsafe` e os limites associados não mostraram discrepância de memória na leitura estática. O cleanup via `rustables`, P57 e outras plataformas permanecem fora do recorte.

Atualização de 12/12/2026: [P111 analisa o parser DNS `IPV6_PKTINFO` do FIPS](../analysis/A00-P111-FIPS-DNS-PKTINFO-ALIGNMENT-REVIEW-2026-12-12.md): potencial UB condicional por falta de alinhamento expresso do buffer `cmsghdr`, sem reprodução; `MSG_CTRUNC` pode cair no fail-open se o ifindex faltar, mas não se demonstrou truncagem no socket atual.

Atualização de 12/12/2026: [P112 rastreia o lifetime do `Batch` `rustables` no FIPS](../analysis/A00-P112-FIPS-RUSTABLES-BATCH-LIFETIME-REVIEW-2026-12-12.md): o cleanup chama `Batch::send`; rebuild serializa pelo mesmo pacote e envia pelo socket próprio. [P148](../analysis/A00-P148-FIPS-RUSTABLES-BATCH-DROP-SOUNDNESS-QUALIFICATION-2026-12-12.md) confirma que o achado se aplica ao `rustables 0.8.8` travado no FIPS v0.5.3: a API segura permite descartar `Batch` com o buffer liberado antes do writer que contém a referência mutável. Defeito estático de soundness fortemente indicado, sem UB reproduzida; revisão/correção upstream antes de adoção. [P158](../analysis/A00-P158-RUSTABLES-090-BATCH-OWNERSHIP-FOLLOWUP-2026-12-12.md) encontra o mesmo desenho em 0.9.0. [P194](../analysis/A00-P194-FIPS-MASTER-RUSTABLES-REACHABILITY-RECHECK-2026-12-12.md) registra que o FIPS `master` `0.6.0-dev` não inclui `rustables` no lockfile; [P195](../analysis/A00-P195-FIPS-MASTER-CONNTRACK-DUMP-INTERRUPTION-REVIEW-2026-12-12.md) examina o leitor conntrack substituto e encontra aceitação de `NLM_F_DUMP_INTR` sem nova tentativa; seu efeito é condicional à omissão de sessão ativa e à duração durante TTL + grace. [P196](../analysis/A00-P196-FIPS-MASTER-CONNTRACK-TICK-CATCHUP-REVIEW-2026-12-12.md) analisa o agendamento desse leitor: ticks perdidos podem iniciar snapshots completos consecutivos pela política `Burst`, se um ciclo superar 10 s. P148 permanece ligado ao release `v0.5.3`, e P57/alinhamento é separado.

Atualização de 12/12/2026: [P113 revisa ancillary data e truncagem no UDP Linux do FIPS](../analysis/A00-P113-FIPS-LINUX-UDP-ANCILLARY-AND-TRUNCATION-REVIEW-2026-12-12.md): `cmsghdr` é acessado a partir de storage `u8` sem alinhamento expresso; `MSG_TRUNC`/`MSG_CTRUNC` não são avaliados antes do encaminhamento/contagem. O parser FMP compara comprimentos e autentica frames; sem bypass demonstrado.

Atualização de 12/12/2026: [P114 revisa a passagem SCM_RIGHTS no FIPS](../analysis/A00-P114-FIPS-UNIX-FD-PASSING-REVIEW-2026-12-12.md): storage alinhado, descritores com ownership RAII e erro em MSG_CTRUNC; nenhum vazamento confirmado. MSG_TRUNC não é exposto no accept e continua como robustez residual.

Atualização de 12/12/2026: [P115 revisa EINTR nos sockets locais do FIPS](../analysis/A00-P115-FIPS-UNIX-SOCKET-EINTR-REVIEW-2026-12-12.md): recv/send/sendmsg internos não repetem o errno; chamadas interrompidas podem fechar fluxo/listener, parar o writer ou falhar o handoff. Condição local não reproduzida; sem caminho remoto demonstrado.

Atualização de 12/12/2026: [P116 revisa o dreno UDP conectado Linux do FIPS](../analysis/A00-P116-FIPS-CONNECTED-UDP-DRAIN-REVIEW-2026-12-12.md): recvmmsg sem retry EINTR pode encerrar o worker por peer; buffer fixo de 1.600 bytes não acompanha MTU configurável maior, embora o parser rejeite comprimentos divergentes. Efeitos condicionais de disponibilidade; sem corrupção ou bypass confirmado.

Atualização de 12/12/2026: [P117 revisa o envio em lote Linux do FIPS](../analysis/A00-P117-FIPS-LINUX-ENCRYPT-WORKER-BATCH-SEND-REVIEW-2026-12-12.md): buffer ancillary do UDP_GSO não garante alinhamento de `cmsghdr`, com UB potencial se o endereço estiver desalinhado; EINTR/erro duro pode descartar grupos pendentes. Sem medição, reprodução ou gatilho remoto demonstrado.

Atualização de 12/12/2026: [P118 revisa o socket AF_PACKET Ethernet Linux do FIPS](../analysis/A00-P118-FIPS-LINUX-ETHERNET-SOCKET-REVIEW-2026-12-12.md): FD sem `SOCK_CLOEXEC` pode ser herdado por subprocesso e MTU acima de 65.535 pode ser truncado para `u16`; buffer de receive pode truncar frame sem `MSG_TRUNC`, mas o parser rejeita comprimentos acima do prefixo. Efeitos locais condicionais, sem corrupção ou bypass demonstrados.

Atualização de 12/12/2026: [P119 revisa o FD duplicado do writer TUN Linux](../analysis/A00-P119-FIPS-LINUX-TUN-WRITER-FD-REVIEW-2026-12-12.md): `dup` cria o novo FD com `FD_CLOEXEC` desligado; se houver subprocesso no mesmo processo enquanto o writer está ativo, ele pode herdar acesso à fila TUN. O `File` fecha a posse corretamente; sem filho ou efeito remoto observado.

Atualização de 12/12/2026: [P120 revisa a crate `tun` Linux fixada pelo FIPS](../analysis/A00-P120-FIPS-TUN-CRATE-LINUX-REVIEW-2026-12-12.md): criação normal valida nome e marca os FDs com CLOEXEC. O ramo público `raw_fd` aceita `tun_name` sem limite e `request()` copia esse comprimento para `ifreq`, com risco de escrita fora do objeto se excessivo; esse ramo não é usado pelo Ideal Mesh.

Atualização de 12/12/2026: [P121 revisa cleanup proxy NDP Linux](../analysis/A00-P121-FIPS-LINUX-GATEWAY-PROXY-NDP-CLEANUP-REVIEW-2026-12-12.md): `remove_proxy_ndp` descarta o endereço rastreado antes de classificar falha; o evento do pool é consumido uma vez e o cleanup no shutdown usa apenas a lista restante. Uma falha local que preserve o objeto pode deixar anúncio proxy NDP sem mapping correspondente; sem impacto remoto demonstrado.

Atualização de 12/12/2026: [P122 revisa a rota local do pool Linux](../analysis/A00-P122-FIPS-LINUX-GATEWAY-LOCAL-ROUTE-CLEANUP-REVIEW-2026-12-12.md): após falha de `ip route del`, `route_added` é zerada; no próximo start, “File exists” é aceito sem tracking. Uma rota `local` residual pode continuar após restart; a entrega à pilha local não prova acesso a serviço nem supera firewall externo.

Atualização de 12/12/2026: [P123 revisa retry de inclusão proxy NDP](../analysis/A00-P123-FIPS-GATEWAY-PROXY-NDP-ADD-RETRY-REVIEW-2026-12-12.md): falha é registrada sem retry; reconsulta DNS reutiliza o mapping e não emite `MappingCreated` de novo. VIP anunciado pode ficar inalcançável para clientes que dependem do proxy; sem runtime ou exploração demonstrados.

Atualização de 12/12/2026: [P124 revisa serialização no listener DNS](../analysis/A00-P124-FIPS-GATEWAY-DNS-HEAD-OF-LINE-REVIEW-2026-12-12.md): a task do listener aguarda o upstream por até 5 s antes do próximo receive. Consultas seguintes podem atrasar se o upstream estiver lento; alcance depende de clientes conseguirem consultar o listener ou encaminhador.

Atualização de 12/12/2026: [P125 revisa backpressure de eventos de mapping](../analysis/A00-P125-FIPS-GATEWAY-MAPPING-EVENT-BACKPRESSURE-REVIEW-2026-12-12.md): o handler DNS espera `send().await` no canal de 64 eventos. Consumidor serial aguarda subprocesso `ip` sem timeout local no recorte; se a fila saturar, a resposta DNS pode ficar pendente. Efeito condicional; sem reprodução.

Atualização de 12/12/2026: [P126 revisa supervisão durante comando `ip`](../analysis/A00-P126-FIPS-GATEWAY-SHUTDOWN-DURING-IP-COMMAND-REVIEW-2026-12-12.md): o loop só reavalia sinais, término do worker NAT e encerramento DNS após `output().await`. Uma operação proxy NDP que ultrapasse o prazo externo pode atrasar ou impedir cleanup; cenário não reproduzido.

Atualização de 12/12/2026: [P127 revisa resultado do cleanup NAT](../analysis/A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md): timeout/desconexão retornam `Ok(())`; erro confirmado vira warning sem alterar exit code. Gateway sempre registra “shutdown complete”. Estado residual não foi verificado; o próximo start refaz o rebuild.

Atualização de 12/12/2026: [P128 revisa backlog do worker NAT](../analysis/A00-P128-FIPS-GATEWAY-NAT-COMMAND-BACKLOG-REVIEW-2026-12-12.md): canal Crossbeam unbounded recebe comandos sem backpressure enquanto o worker reconstrói a tabela; mappings podem produzir comandos ao longo do tempo, mesmo com ceiling de mappings vivos. Backlog condicional e não medido; Stop pode ficar atrás dele.

Atualização de 12/12/2026: [P129 revisa erro de leitura conntrack](../analysis/A00-P129-FIPS-GATEWAY-CONNTRACK-READ-FAILURE-REVIEW-2026-12-12.md): falhas viram snapshots vazios, zerando sessões observadas; sem consulta DNS renovando o mapping, erro sustentado além de TTL + grace pode interromper fluxo ainda ativo. Proc só cai para Netlink em `NotFound`. Condicional, sem reprodução.

Atualização de 12/12/2026: [P130 revisa o custo do snapshot conntrack](../analysis/A00-P130-FIPS-GATEWAY-CONNTRACK-SNAPSHOT-COST-REVIEW-2026-12-12.md): o gateway lê todas as linhas proc ou percorre o dump IPv6 Netlink a cada tick de 10 s, sem filtrar pelo pool nem impor orçamento local. CPU/heap acompanham a tabela; o efeito em deployment não foi medido.

Atualização de 12/12/2026: [P131 revisa shutdown durante o tick](../analysis/A00-P131-FIPS-GATEWAY-SHUTDOWN-WAITS-FOR-CONNTRACK-REVIEW-2026-12-12.md): o sinal de parada não interrompe awaits do branch atual; o processo aguarda `tick_task` antes do cleanup de rede/NAT. Atraso acima do prazo externo depende do tempo de leitura/gravação e não foi reproduzido.

Atualização de 12/12/2026: [P132 revisa sinal durante startup](../analysis/A00-P132-FIPS-GATEWAY-STARTUP-CONNTRACK-SIGNAL-REVIEW-2026-12-12.md): depois de criar tabela NAT e rota, o processo faz uma sondagem e até três leituras conntrack antes do loop de sinais. Se uma parada superar o prazo externo, cleanup pode não começar; cenário condicional e não reproduzido.

Atualização de 12/12/2026: [P133 revisa a duração do cleanup final de rede](../analysis/A00-P133-FIPS-GATEWAY-SEQUENTIAL-NETWORK-CLEANUP-DEADLINE-REVIEW-2026-12-12.md): remoções proxy NDP aguardam subprocessos `ip` em série e a rota é tentada depois; Stop NAT só começa quando essa fase retorna. Não há deadline local ou total nessa sequência. Exceder o prazo externo é condicional e não foi observado.

Atualização de 12/12/2026: [P134 revisa rollback NAT em falha de startup](../analysis/A00-P134-FIPS-GATEWAY-STARTUP-NAT-ROLLBACK-ERROR-REVIEW-2026-12-12.md): erros ao aplicar port-forwards ou adicionar rota chamam cleanup direto, mas ignoram seu resultado. O gateway sai com erro primário, sem registrar se a tabela foi removida; possível estado residual depende de falha local no rollback e não foi observado.

Atualização de 12/12/2026: [P135 revisa falha ao criar o worker NAT](../analysis/A00-P135-FIPS-GATEWAY-NAT-WORKER-STARTUP-CLEANUP-REVIEW-2026-12-12.md): a thread pode falhar depois de NAT/rota instalados; a closure que possui tabela e receiver é descartada. O gateway tenta Stop, mas o canal já está fechado e a exclusão explícita da tabela não é alcançada. Condição local; estado do kernel não observado.

Atualização de 12/12/2026: [P136 revisa panic no worker NAT](../analysis/A00-P136-FIPS-GATEWAY-NAT-WORKER-PANIC-CLEANUP-REVIEW-2026-12-12.md): panic em apply pode encerrar o worker sem chamar cleanup; o gateway detecta a saída, mas Stop falha com receiver descartado. O teste existente não verifica cleanup; sem gatilho real nem estado do kernel confirmados.

Atualização de 12/12/2026: [P137 revisa privilégios das unidades systemd](../analysis/A00-P137-FIPS-SYSTEMD-DAEMON-PRIVILEGE-REVIEW-2026-12-12.md): daemon e gateway não declaram User/Group nem limites de capabilities e executam como root no padrão de systemd. Há hardening parcial e necessidade legítima de privilégios de rede; risco de impacto ampliado após comprometimento é condicional. Sem exploração ou configuração efetiva do host observadas.

Atualização de 12/12/2026: [P138 mapeia dependências de privilégio Linux](../analysis/A00-P138-FIPS-LINUX-PRIVILEGE-DEPENDENCY-MATRIX-2026-12-12.md): TUN/NAT/conntrack/rota apontam para CAP_NET_ADMIN, Ethernet para CAP_NET_RAW, e BLE varia por grupo/capabilities. /run/fips compartilhado root:fips 0750, socket do gateway e chave 0600 exigem resolver ownership antes de um perfil não-root. Matriz mínima não validada.

Atualização de 12/12/2026: [P139 revisa Circuit Relay v2 no rust-libp2p](../analysis/A00-P139-RUST-LIBP2P-CIRCUIT-RELAY-ADMISSION-REVIEW-2026-12-12.md): o servidor é opcional e pode autoanunciar HOP após endereço externo confirmado. Limites globais existem, mas as cotas por peer para reservas e circuitos admitem um item acima; sem teste ou tráfego, sem nota ou adoção.

Atualização de 12/12/2026: [P140 revisa a admissão de providers Kademlia](../analysis/A00-P140-RUST-LIBP2P-KADEMLIA-PROVIDER-STORE-ADMISSION-REVIEW-2026-12-12.md): o teto `max_provided_keys` também conta chaves remotas; entradas expiradas são limpas por consulta, e saturação por chave pode retornar Ok sem guardar o provider local. Sem build, testes ou tráfego; sem nota ou adoção.

Atualização de 12/12/2026: [P141 revisa ACKs de `PUT_VALUE` com filtragem](../analysis/A00-P141-RUST-LIBP2P-KADEMLIA-PUT-RECORD-ACK-SEMANTICS-REVIEW-2026-12-12.md): `FilterBoth` não vincula o ACK ao armazenamento; o teste-fonte aceita quorum com descarte em todos os receptores. Publisher alegado local também retorna antes do filtro. Sem build/testes/tráfego executados; sem nota ou adoção.

Atualização de 12/12/2026: [P142 revisa a associação de chave em `GET_VALUE`](../analysis/A00-P142-RUST-LIBP2P-KADEMLIA-GET-VALUE-KEY-BINDING-REVIEW-2026-12-12.md): o handler pode emitir `FoundRecord` sem comparar a chave do registro com a chave consultada; a aplicação deve validar a associação e o conteúdo. Sem build/testes/tráfego; sem nota ou adoção.

Atualização de 12/12/2026: [P143 revisa TTL subsegundo em Kademlia](../analysis/A00-P143-RUST-LIBP2P-KADEMLIA-SUBSECOND-TTL-REVIEW-2026-12-12.md): `as_secs()` pode serializar TTL positivo abaixo de 1 s como `0`, que o decoder entende como `expires: None`. Impacto condicionado a uso de expiração subsegundo e política remota; sem build/testes/tráfego, sem nota ou adoção.

Atualização de 12/12/2026: [P144 revisa validação de `PUT_VALUE`](../analysis/A00-P144-RUST-LIBP2P-KADEMLIA-PUT-VALUE-REQUEST-VALIDATION-REVIEW-2026-12-12.md): `record` ausente vira registro vazio e a chave externa não é comparada à interna; MemoryStore default pode armazenar uma entrada vazia se houver capacidade. Lacuna de parsing, sem bypass demonstrado; sem build/testes/tráfego, sem nota ou adoção.

Atualização de 12/12/2026: [P145 faz intake de quatro ports Rust de Reticulum](../analysis/A00-P145-RETICULUM-RUST-CANDIDATE-INTAKE-2026-12-12.md). Entram rsReticulum, Beechat Reticulum-rs e rns-rs; Rusticulum/jrl290 passa a referência P2 conforme seu README. Inventário com 22 projetos; sem avaliação de código, licença ou interoperabilidade, sem nota ou adoção. A ficha parcial está em [FICHA-RETICULUM-RUST](FICHA-RETICULUM-RUST.md).

Atualização de 12/12/2026: [P146 compara enforcement de stamps no rns-rs com Reticulum 1.6.2](../analysis/A00-P146-RNS-RS-STAMP-ENFORCEMENT-DIVERGENCE-REVIEW-2026-12-12.md): `enforce_stamps = no` desliga duas barreiras de proof-of-work que upstream mantém ligadas. Divergência intencional para peers antigos; efeito é reduzir proteção contra abuso de recursos, não bypass de identidade demonstrado. Assinatura do tag não verificada localmente; sem build/testes/interop, sem nota ou adoção.

Atualização de 12/12/2026: [P190 revisa o contador Claude CI na PR Freenet #6316](../analysis/A00-P190-FREENET-CLAUDE-CI-ATTEMPT-COUNT-REVIEW-2026-12-12.md): o fallback do `grep -c` duplica o zero quando não há marcadores e impede a primeira tentativa do job; a correção `|| true` mantém um único número. PR aberta, sem teste de regressão ou execução completa do job; estado dos checks obrigatórios pós-reabertura não confirmado. Sem nota ou adoção.

Atualização de 12/12/2026: [P191 rechecagem da PR de renovação local-hit Freenet #6789](../analysis/A00-P191-FREENET-LOCAL-HIT-RENEWAL-STATUS-RECHECK-2026-12-12.md): CI passou no head atual, mas o merge permanece adiado até teste diferencial de entrega de UPDATE; capacidade do scheduler e first hop não progressivo seguem limites. Sem nota ou adoção.

Atualização de 12/12/2026: [P192 rechecagem do rollout SSHSIG Freenet](../analysis/A00-P192-FREENET-SSHSIG-MERGE-ROLLOUT-RECHECK-2026-12-12.md): merge da #6826 confirmado no `main`; release `v0.2.177` e instalador público ainda sem `.sshsig`/verificação SSHSIG, e o fallback do core segue permissivo sem asset ou verificador. P149 permanece aberto. Sem nota ou adoção.

Atualização de 12/12/2026: [P193 reavalia a PR #6829 de aviso de assinatura](../analysis/A00-P193-FREENET-UNVERIFIED-INSTALL-WARNING-PR-REVIEW-2026-12-12.md): o aviso é mais claro, mas o instalador continua com manifest não autenticado sem assinatura/verificador. O gate de release exige `.sshsig` e os testes correspondentes foram restaurados em `cb16e61`. PR aberta; P149 segue aberto. Sem nota ou adoção.

Atualização de 12/12/2026: [P197 revisa o serializador nftables do FIPS `master`](../analysis/A00-P197-FIPS-MASTER-NFTABLES-ENCODER-STATIC-REVIEW-2026-12-12.md): não foi encontrada divergência estática nos atributos e expressões examinados; a máscara `ct state` é compatível com a representação nativa do kernel Linux fixado. A política efetiva desse snapshot aceita o tipo de chain enviado sem NUL. Sem build, testes ou runtime; sem nota ou adoção, Gate A00 pendente.

Atualização de 12/12/2026: [P198 revisa hooks e prioridades das chains NAT do FIPS `master`](../analysis/A00-P198-FIPS-MASTER-NAT-HOOK-CHAIN-SEMANTICS-REVIEW-2026-12-12.md): os hooks e prioridades examinados correspondem aos estágios nftables documentados. As chains de filtro mantêm a política padrão accept e aplicam bloqueios específicos, não um firewall geral. Sem runtime, testes ou nota de adoção.

Atualização de 12/12/2026: [P199 examina a revogação de port-forward no FIPS `master`](../analysis/A00-P199-FIPS-MASTER-NAT-CONNTRACK-PORT-FORWARD-REVOCATION-REVIEW-2026-12-12.md): remover a regra impede novos bindings, mas sessões conntrack já existentes preservam DNAT/SNAT até expirar. Não há flush nem drain específico para forwards; o firewall empacotado aceita `established,related` antes dos drop-ins. Comportamento de sessão estabelecida pode ser esperado, mas corte imediato não foi demonstrado. Sem runtime/testes ou classificação como vulnerabilidade.

Atualização de 12/12/2026: [P200 confere a validação do prefixo passado ao NAT no FIPS `master`](../analysis/A00-P200-FIPS-MASTER-NAT-POOL-PREFIX-VALIDATION-REVIEW-2026-12-12.md): a pool rejeita `/0` e `>= /128` no caminho do binário, porém o construtor público `NatManager::new` não valida sua tupla; chamada direta com `/0` chega a shift por 128 bits, que panica com overflow checks ou gera máscara `/128` sem checks. Robustez de API diante de argumento inválido, sem falha no caminho suportado ou cenário remoto demonstrado. Sem testes/runtime ou mudança de nota.

Atualização de 13/12/2026: [P201 revalida a fila de comandos NAT no FIPS `master`](../analysis/A00-P201-FIPS-MASTER-NAT-QUEUE-RECHECK-2026-12-13.md): `NatDriver` ainda usa fila unbounded e o repasse dos eventos não aguarda capacidade. O snapshot atual também tem limite de 64 consultas `.fips`, pool com burst 50/10 novas mappings por segundo e batching de comandos. Backlog persistentemente crescente depende do throughput total do lote e não foi demonstrado nem medido; P128 segue preso ao release v0.5.3.

Atualização de 13/12/2026: [P202 reavalia o custo conntrack no FIPS `master`](../analysis/A00-P202-FIPS-MASTER-CONNTRACK-SNAPSHOT-RESOURCE-RECHECK-2026-12-13.md): o probe de startup materializa snapshot sem escopo e o descarta; o prefixo posterior não dá teto numérico de entradas, proc carrega o arquivo inteiro e Netlink continua percorrendo o dump IPv6. O efeito em memória/CPU depende da tabela real; sem medição, OOM ou falha operacional demonstrados. P130 permanece ligado ao v0.5.3.

Atualização de 13/12/2026: [P203 revalida o fallback conntrack no FIPS `master`](../analysis/A00-P203-FIPS-MASTER-CONNTRACK-PROC-FALLBACK-RECHECK-2026-12-13.md): Netlink continua sendo tentado somente quando `/proc/net/nf_conntrack` está ausente. Outros erros viram snapshot vazio e podem deixar de manter sessão se persistirem por TTL + grace sem consulta DNS renovadora. O código e um teste-fonte registram essa política como intencional; sem execução ou reprodução. P129 permanece referente ao `v0.5.3`.

Atualização de 13/12/2026: [P204 revalida o transcript Noise no FIPS `master`](../analysis/A00-P204-FIPS-MASTER-NOISE-TRANSCRIPT-AAD-RECHECK-2026-12-13.md): AAD do handshake permanece vazio e a documentação upstream o declara invariante do wire, então interoperabilidade direta com Noise conforme exige versão/decisão de protocolo. O hash ainda tem getter público, mas não foi localizado consumidor interno de produção no branch atual, diferentemente do `v0.5.3`. Sem teste, vetores ou interop; P54 permanece associado ao release.

Atualização de 13/12/2026: [P205 revalida a replay window 32-bit no FIPS `master`](../analysis/A00-P205-FIPS-MASTER-REPLAY-WINDOW-32BIT-RECHECK-2026-12-13.md): a conversão `u64`→`usize` antes do bound continua permitindo alias modular em ARM32. O receive usa a janela compartilhada por FMP/FSP; o limite elevado do rekey só acompanha counters enviados. ARMv7 Android e Cortex-A7 OpenWrt continuam declarados, sem build/CI confirmado. Requer frame válido e chave, sem falsificação de AEAD por terceiro demonstrada; P82–P84 cobrem o release.

Atualização de 13/12/2026: [P206 confirma o resultado CI ARMv7](../analysis/A00-P206-FIPS-MASTER-ARMV7-CI-RESULT-RECHECK-2026-12-13.md) no mesmo SHA do P205: o job Android cross-check passou com Clippy da biblioteca via `cargo-ndk` para `armeabi-v7a`. É confirmação de cross-compilation/checagem estática, não runtime ou teste do cenário de replay. O build OpenWrt Cortex-A7 segue sem resultado verificado; a conclusão P205 permanece.

Atualização de 13/12/2026: [P207 cruza a exigência anti-replay do Ideal Mesh com G1](../analysis/A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md). SECURITY e SPEC v0.7 exigem rejeitar replay e testar isso em M1, mas faltam janela, counters/epochs, reordenação e concorrência como critérios de aceite do protótipo. Propõe gate técnico para revisão humana depois de A00; não altera SPEC, nota ou arquitetura.

Atualização de 13/12/2026: [P208 revisa o cache anti-replay de envelopes Veilid](../analysis/A00-P208-VEILID-ENVELOPE-REPLAY-CACHE-EVICTION-REVIEW-2026-12-13.md): 1024 timestamps por peer podem ser evictados antes do fim da janela default de 10 s; uma cópia assinada ainda fresca pode então passar de novo pelo filtro. A perda do estado LRU de 16.384 peers também cria ramo de primeiro contato sem checagem de idade. `v0.5.8` e os arquivos relevantes do `main` observado são idênticos.

Atualização de 13/12/2026: [P209 segue o replay até o RPC Veilid](../analysis/A00-P209-VEILID-RPC-APP-MESSAGE-REPLAY-FOLLOWUP-2026-12-13.md): no handler `AppMessage`, um statement reaceito pode emitir novamente o callback ao app; isso não demonstra efeito duplicado porque o consumidor pode ser idempotente. Quatro arquivos RPC do `v0.5.8` coincidem por blob com o `main` observado. Sem reprodução, teste, nota ou adoção.

Atualização de 13/12/2026: [P210 revalida o rollout da assinatura do bootstrap Freenet](../analysis/A00-P210-FREENET-BOOTSTRAP-SIGNATURE-ROLLOUT-RECHECK-2026-12-13.md): o core `main` integrou #6829 e acrescentou verificação SSHSIG quando disponível, mas a fonte e o endpoint web permanecem no blob anterior sem SSHSIG; a release `v0.2.177` também não publica o asset. O novo caminho continua sem autenticação se faltarem assinatura/verificador. P149 segue aberto. Sem execução, nota ou adoção.

Atualização de 13/12/2026: [P211 revisa a cobertura de testes da replay window ARM32 no FIPS `master`](../analysis/A00-P211-FIPS-REPLAY-WINDOW-32BIT-TEST-COVERAGE-REVIEW-2026-12-13.md): não há teste-fonte do salto acima de `2^32` que revalide frame antigo; CI armv7 executa Clippy da biblioteca, enquanto os testes rodam em Ubuntu nativo. Lacuna de regressão, sem falha observada; sem teste executado, nota ou adoção.

Atualização de 13/12/2026: [P212 reavalia a prontidão das saídas A00](../analysis/A00-P212-GATE-READINESS-RECHECK-2026-12-13.md): G0 local está concluído, mas as fichas principais, perfis de licença/SBOM e riscos seguem parciais; execução comparativa, benchmarks, atlas upstream, ADR/fallback e revisão humana seguem pendentes. FIPS e Freenet mantêm os SHAs recentes; rust-libp2p permanece no release auditado. A00 não autoriza integração ainda.

Atualização de 13/12/2026: [P213 revalida o baseline rust-libp2p](../analysis/A00-P213-RUST-LIBP2P-LATEST-RELEASE-RELAY-RECHECK-2026-12-13.md): o release marcado `Latest` segue `v0.57.1`; `master` corrigiu apenas o teto por peer de circuitos e adicionou teste-fonte. O teto de reservas ainda permite N+1; achados Kademlia P140–P144 seguem aplicáveis às fontes não alteradas. Sem teste executado, release corrigido, nota ou adoção.

Atualização de 13/12/2026: [P214 verifica os resultados CI de `master`](../analysis/A00-P214-RUST-LIBP2P-RELAY-CI-RESULT-RECHECK-2026-12-13.md): o job `Test libp2p-relay`, que executa todos os testes do crate, passou no SHA atual; o job geral falhou em `cargo-deny` e dois jobs de interoperabilidade falharam, sem diagnóstico completo acessível. O release estável segue sem a correção; reservas continuam N+1.

Atualização de 13/12/2026: [P217 gera SBOM Freenet nativo Linux](../analysis/A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md): `v0.2.177`, 403 nós incluindo raiz, 1.169 arestas e 92 dependências diretas; gerador Rust reproduzível e validação CycloneDX 1.6 passaram. P25/P216 são compilação cruzada Windows→Linux (405 externos, 1.172 arestas, 93 diretas). Escopo limitado a um perfil; sem nota, seleção ou adoção.

Atualização de 13/12/2026: [P218 completa SBOMs nativos dos comparadores primários](../analysis/A00-P218-NATIVE-LINUX-SBOMS-FIPS-LIBP2P-2026-12-13.md): FIPS `v0.5.3` tem 303 nós/700 arestas/40 diretas; rust-libp2p `v0.57.1` Noise+QUIC sem defaults tem 206/496/14. Os dois schemas validaram; escopo A00, notas e seleção permanecem pendentes.

Atualização de 13/12/2026: [P219 confere os archives Cargo](../analysis/A00-P219-CARGO-ARCHIVE-CHECKSUM-VERIFICATION-2026-12-13.md): 899 dependências de registry dos três SBOMs nativos tiveram hash igual ao checksum do lockfile; dez crates rust-libp2p são locais do workspace. Isso não verifica arquivos/notices de licença ou proveniência do publicador; nenhuma nota/seleção muda.

Atualização de 13/12/2026: [P220 inventaria arquivos de licença/notices](../analysis/A00-P220-CRATE-LICENSE-NOTICE-PATH-INVENTORY-2026-12-13.md): 41 associações de dependência nos perfis nativos não apresentam caminho convencional; seis declaram GPL/LGPL/WTFPL. O pacote libp2p e dez crates locais não listam arquivo convencional, embora o checkout tenha `LICENSE`. Revisão de conteúdo/compatibilidade pendente; sem nota ou seleção.

Atualização de 13/12/2026: [P221 reconcilia os seis casos GPL/LGPL/WTFPL](../analysis/A00-P221-CRATE-LICENSE-SOURCE-RECONCILIATION-2026-12-13.md) com metadata VCS e commits upstream; [P222 faz scan textual nos outros 35 archives](../analysis/A00-P222-REMAINING-CRATE-LICENSE-TEXT-SCREEN-2026-12-13.md). Os hashes Cargo conferem e alguns READMEs/headers referenciam ou indicam licenças; isso ainda não valida cadeia de copyright, entrega de termos, compatibilidade ou modo de distribuição. Sem alteração de nota ou adoção.

Atualização de 13/12/2026: [P223 confronta os assets nos sources fixados](../analysis/A00-P223-SOURCE-LICENSE-ASSET-RECONCILIATION-2026-12-13.md): 16/17 árvores trazem documentos integrais de licença que faltam nos archives; a árvore do `if-watch` também não contém arquivo convencional. Para os dois crates bitcoin, tags externos e hash de arquivos resolvem a falta de metadata VCS. A análise de distribuição continua sem parecer ou decisão de seleção.

Atualização de 13/12/2026: [P224 reconcilia os 18 casos manifest-only](../analysis/A00-P224-FINAL-MANIFEST-ONLY-SOURCE-RECONCILIATION-2026-12-13.md). Treze sources têm textos integrais ausentes dos archives; cinco não têm arquivo convencional na árvore fixada. Um arquivo MIT de `match-lookup` começa com espaço no nome. Nenhuma pontuação ou decisão de adoção muda; obrigações da distribuição continuam para revisão.
