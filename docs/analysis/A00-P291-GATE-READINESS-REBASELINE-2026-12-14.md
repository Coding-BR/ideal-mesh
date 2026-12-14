# A00 P291 — rebaseline de prontidão após P266–P290

Data: 14/12/2026. **Gate A00 PENDENTE; matriz N/D; nenhum candidato aprovado.**

## Objetivo, escopo, riscos e aceite

**Objetivo:** atualizar o retrato P265 com os relatórios P266–P290 e identificar o conjunto de evidências ainda necessário antes de escolher ou integrar uma fundação de rede.

**Escopo:** registros A00 locais dos três comparadores prioritários, status de suas fichas e da matriz, revisão de licença do repositório Ideal Mesh e estado dos gates de distribuição do Freenet. Não consulta novamente branches, PRs, releases, endpoints ou configurações privadas dos upstreams; cada conclusão externa continua limitada à consulta e ao pin identificados no respectivo relatório.

**Riscos:** confundir branch móvel com release auditado; tratar análise estática, teste-fonte ou CI de outro escopo como prova de comportamento em runtime; pontuar candidatos sem critérios comparáveis; começar integração antes de fechar ADR-0005.

**Interfaces afetadas:** documentação de auditoria, fichas e índices A00. Nenhum protocolo, dependência, código executável, ADR ou snapshot é alterado.

**Aceite:** consolidar os principais deltas por candidato, preservar a distinção entre evidência e inferência, listar bloqueios remanescentes e manter notas/seleção pendentes enquanto os critérios não têm evidência suficiente.

## Deltas documentados desde P265

| Comparador / tema | O que a evidência posterior acrescenta | O que continua sem comprovação |
|---|---|---|
| **FIPS — rekey, retries e liveness** | P268–P276 refinam a sequência de rekey FMP, retry, heartbeat e reap no `master`. P276 corrige P272: o receive loop serial torna `PendingLimit` inalcançável no caminho de produção revisto. O bucket `EstablishedLink` ainda pode recusar uma rajada de retries sob as hipóteses do relatório; sinais de recusa dependem de logs DEBUG e não há contador dedicado. | Nenhuma falha persistente, indisponibilidade ou pressão operacional foi medida. P277–P280 não localizam cobertura integrada de vários peers, bucket compartilhado, recusa e recuperação após refill; o release `v0.5.3` tem cenário integrado de um par, que não substitui esse caso. [P268](A00-P268-FIPS-REKEY-RETRY-COUNTER-REACHABILITY-2026-12-14.md) · [P276](A00-P276-FIPS-ESTABLISHED-MSG1-RETRY-BURST-RECHECK-2026-12-14.md) · [P280](A00-P280-FIPS-V053-INTEGRATED-REKEY-LIMITER-COVERAGE-2026-12-14.md). |
| **FIPS — replay ARM32** | P290 revalida no SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa` o narrowing de `u64` antes da comparação da janela. Os testes-fonte não contêm a sequência de alias acima de `2^32`. O CI do SHA terminou com sucesso, mas o job Android armv7 roda Clippy, não os testes de replay. | A regressão precisa ser executada com semântica de 32 bits; o cenário continua estático, sem alcance operacional medido. O SHA é `master` em desenvolvimento, não o pin release `v0.5.3`. [P290](A00-P290-FIPS-ARM32-REPLAY-CURRENT-CI-RECHECK-2026-12-14.md). |
| **Freenet — bootstrap e recovery** | P281–P288 separam assinatura do updater, release e instaladores: o fluxo normal da `v0.2.177` validou o `.sigset`; `install.sh` servido não acompanha `core/main` e pode prosseguir sem verificador; `install.ps1` servido valida Authenticode dos executáveis, mas não consome `.sigset`. P284 encontra recovery documentado, sem ensaio público ou custódia demonstrada. P288 define oito critérios para P149. | P149 não fecha: política por plataforma, testes negativos de instalação, rollout Unix, downgrade/recovery, prova de custódia e revisão independente permanecem incompletos ou não atendidos conforme a matriz P288. Evidência de CI de release não demonstra execução local do instalador. [P281](A00-P281-FREENET-BOOTSTRAP-SIGSET-ROLLOUT-RECHECK-2026-12-14.md) · [P284](A00-P284-FREENET-MANUAL-RECOVERY-SIGNING-ROTATION-AUDIT-2026-12-14.md) · [P288](A00-P288-P149-BOOTSTRAP-CLOSURE-CRITERIA-2026-12-14.md). |
| **rust-libp2p — relay** | P266/P267/P282 reavaliam duas mudanças propostas separadas: limite de circuitos por peer e renovação no teto global. Nos heads consultados, os PRs permaneciam abertos; o limite integrado de reservas ainda permite N+1. P267 delimita que a proposta de renovação mantém rate limit e não decide a política de capacidade do Ideal Mesh. | Sem correção integrada ao release consultado, sem validação dos PRs por CI de teste concluído nas consultas registradas e sem decisão da política de slots, renovação e frequência. Não inferir que propostas abertas corrigem o release `v0.57.1`. [P266](A00-P266-RUST-LIBP2P-RELAY-RESERVATION-PR-RECHECK-2026-12-14.md) · [P267](A00-P267-RUST-LIBP2P-RELAY-RENEWAL-RATE-LIMITER-SCOPE-2026-12-14.md) · [P282](A00-P282-RUST-LIBP2P-RELAY-PR-CHECK-RECHECK-2026-12-14.md). |
| **Proveniência, dependências e distribuição** | P217–P265 já consolidavam SBOMs, checksums, comparação de archives, atlas e triagem de avisos. P289 verifica que o próprio repositório Ideal Mesh segue público sem licença detectada e explicita que titularidade/escopo precisam de decisão. | As comparações cobrem subconjuntos e não autenticam o processo de publicação upstream; permanecem os casos `directories`, `ring` e `tracing` sem proveniência completa, além de revisão legal/distributiva. A licença do Ideal Mesh depende do titular e não pode ser escolhida nesta auditoria. [P265](A00-P265-GATE-READINESS-REBASELINE-2026-12-14.md) · [P289](A00-P289-PUBLIC-REPO-LICENSING-DECISION-2026-12-14.md). |

## Requisitos de fechamento do Gate A00

| Requisito | Estado após P290 | Evidência que falta |
|---|---|---|
| Perfis comparáveis, pins e fichas por candidato | **Parcial** | Completar perfis/alvos necessários ao produto e manter release estável separado de branch móvel; fichas não são auditoria integral. |
| Segurança e fronteiras de confiança | **Parcial** | Completar revisão dos caminhos relevantes por perfil, executar testes negativos e validar riscos condicionais em ambiente isolado; P290 não é teste ARM32. |
| Dependências, licenças e proveniência | **Parcial** | Resolver gaps de source/publicação, rever licenças conforme distribuição pretendida e registrar titularidade/licença do próprio Ideal Mesh. |
| Builds, interoperabilidade e benchmarks comparativos | **Pendente** | Definir procedimento reproduzível e executar nos pins aprovados, com logs e ambiente rastreável. Nenhum candidato foi compilado ou testado localmente neste trabalho. |
| Matriz de notas e seleção | **Pendente** | Aprovar critérios eliminatórios/pesos e pontuar evidência comparável; hoje as notas seguem N/D. |
| ADR de seleção e fallback | **Pendente** | Decisão fundamentada sobre candidato, composição, plano de substituição e fronteiras de confiança. ADR-0005 segue como processo, não seleção. |
| Revisão humana independente | **Pendente** | Pareceres de segurança/licença e aceite formal do Gate vinculados às evidências e aos pins. |
| Licença e política de contribuição do Ideal Mesh | **Ação do titular** | Definir titularidade, escopo de materiais e condições de contribuição antes de conceder permissões de reutilização. Não altera as notas técnicas, mas afeta publicação e recebimento de contribuições. |

## Resultado e próximo trabalho

P291 atualiza a prontidão sem reduzir o escopo de P265: há progresso documental em cada comparador, mas não existe base de evidência para aprovar um núcleo. FIPS acumula perguntas de replay ARM32 e teste integrado do limiter; Freenet mantém P149 aberto apesar da evidência positiva do `.sigset` no fluxo normal da release; rust-libp2p mantém divergência entre o release e propostas Relay não integradas. Os três continuam sem validação comparativa local, nota ou seleção.

O próximo trabalho técnico recomendado é converter os requisitos pendentes em um plano comparativo único por pin/release: perfil de build, ameaças e casos negativos, interoperabilidade, desempenho, logs/proveniência e ambiente descartável. O plano deve conter a regressão ARM32 e os casos multi-peer do FIPS, os oito critérios de bootstrap/recovery do Freenet e as fronteiras de reserva/renovação do Relay. Execução fica posterior à revisão dos scripts/ferramentas e à preparação do laboratório exigidos por `AGENTS.md`. A decisão de licença do repositório continua sendo uma pendência separada do titular.

Sem mudança de notas, critérios, código, dependências, ADRs, snapshots ou arquitetura. Não consultei novamente os upstreams nesta consolidação; não executei testes, builds, scripts ou tráfego. O Gate A00 permanece PENDENTE.
