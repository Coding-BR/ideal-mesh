# A00 P409 — rebaseline dos candidatos prioritários e do Gate A00

Data: 15/12/2026. **Revisão documental; Gate A00 segue pendente e nenhum candidato foi selecionado.**

## Addendum P427 — opção de laboratório dedicado

P427 propõe duas VMs Linux e switch Hyper-V privado, com mídia offline, critérios de isolamento, orçamento e rollback. A memória livre observada está abaixo do orçamento e a disponibilidade do gerenciamento Hyper-V requer confirmação. O plano não autoriza mudanças no host nem aceita P35; decisões G1, critérios e evidências de isolamento continuam pendentes. [P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).

## Addendum P426 — sem alternativa local identificada para P35

Uma busca read-only por Hyper-V PowerShell, VirtualBox, VMware, QEMU, Multipass e Windows Sandbox não encontrou provedor alternativo; somente Docker Desktop apareceu entre os produtos pesquisados. Isso não exclui VM portátil ou externa, mas nenhuma bancada dedicada ficou disponível nesta consulta. P35 permanece não aceito. P343/P340 referem-se a Hyper-V/WSL sem configuração que prove egress; P424 registra `DefaultOutboundAction=Allow` no Windows Firewall. São camadas distintas, e nenhuma evidência aqui demonstra isolamento efetivo. [P426](A00-P426-P35-ALTERNATE-LOCAL-LAB-INVENTORY-2026-12-15.md).

## Addendum P424 — host Docker Desktop ainda não aceito

Rechecagem read-only em 15/12: WSL só lista `docker-desktop`; contexto `desktop-linux` tem contêineres ativos de outros projetos; Firewall mantém `DefaultOutboundAction=Allow` nos perfis e logging desativado. Isso não comprova bloqueio de egress nem um daemon descartável dedicado. P35 segue sem aceite; ver [P424](A00-P424-P35-DOCKER-DESKTOP-CURRENT-STATE-RECHECK-2026-12-15.md). Nenhum candidato ou teste foi executado.

## Objetivo, escopo e aceite

**Objetivo:** reunir em um quadro curto os papéis, pins de auditoria, evidências mais recentes e bloqueios dos três candidatos prioritários, distinguindo evidência estática, CI upstream e resultados que ainda dependem da bancada P35.

**Escopo:** fichas e relatórios locais até P408 para FIPS, Freenet e rust-libp2p; plano P292; estado local do workspace e da bancada. Os pins listados são os perfis já usados nesta auditoria, não uma declaração de quais são hoje os últimos releases upstream.

**Riscos:** somar notas de projetos que cobrem camadas diferentes; transferir resultados de `master` para um release candidato; interpretar CI upstream ou fonte de testes como resultado reproduzido; executar entrada externa antes de aceitar isolamento.

**Interfaces afetadas:** apenas documentação de auditoria e decisão. Nenhum código, dependência, licença, SPEC, ADR ou snapshot foi alterado.

**Aceite:** indicar o estado atual por papel, preservar incertezas e transformar o próximo passo em uma lista de gates verificáveis sem conceder aprovação implícita.

## Quadro dos candidatos prioritários

| Perfil auditado | Papel no produto | Evidência que existe | Bloqueios que ainda impedem nota ou aprovação |
|---|---|---|---|
| **FIPS `v0.5.3`** | Daemon/overlay de roteamento IP e VPN; não substitui sozinho identidade, política e experiência G1 do Ideal Mesh. | SBOM nativo Linux e checksums foram registrados. A análise P388–P407 detalha replay/rekey e desenha uma fixture multi-peer do limiter FMP com ticks, relógio, retries e perdas controladas. | P292-FIP-01 ainda exige execução com semântica ARM32. P292-FIP-02 segue sem fixture multi-peer implementada/executada. P292-FIP-03/04 ainda precisam de evidência executada para os limites FMP/Noise e transição de counter alto entre epochs/drain. Leitura do source v0.5.3 e cenários propostos não provam comportamento em runtime. [FIP-01–04](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P407](A00-P407-FIPS-V053-FMP-RETRY-DRIVER-TIMING-RECHECK-2026-12-15.md).
| **Freenet `v0.2.177`** | Rede de serviços/contratos e estado compartilhado; não é substituto direto para transporte IP ou sessão G1. | Há SBOM nativo Linux, testes de simulação upstream e evidência de assinatura do fluxo normal de release. P288 divide o bootstrap em oito critérios verificáveis. | P149 continua aberto: Unix ainda pode prosseguir sem autenticação verificável do manifesto; testes negativos do fluxo real de instalação não foram executados; Windows não consome `.sigset`; downgrade/recovery, rollout e revisão independente seguem incompletos. Cobertura de contrato/telemetria upstream não prova privacidade, egress ou integração do Ideal Mesh. [P288](A00-P288-P149-BOOTSTRAP-CLOSURE-CRITERIA-2026-12-14.md) · [P377](A00-P377-FREENET-RELEASE-VERIFIER-FALLBACK-RECHECK-2026-12-14.md) · [P303](A00-P303-FREENET-TELEMETRY-EGRESS-TEST-COVERAGE-2026-12-14.md).
| **rust-libp2p `v0.57.1`** | Biblioteca de transporte/Swarm e Relay; não fornece sozinho daemon, política local, ciclo de vida de identidade ou nomes do produto. | SBOM nativo Linux, hashes dos archives e crosswalk dos 28 entrypoints de build estão documentados. | P292-LIB-01/02 ainda precisam validar fronteiras de reserva e política de renovação no pin. P292-LIB-03 não tem interop do perfil exato: os jobs P350 falharam antes dos testes. Resultados P352/P354 pertencem a um `master` posterior e não podem ser atribuídos ao release. Os 106 membros `ring/pregenerated` continuam sem recibo que demonstre sua origem/publicação. [P349](A00-P349-RUST-LIBP2P-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md) · [P350](A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md) · [P352](A00-P352-RUST-LIBP2P-POST-CANDIDATE-INTEROP-RESULTS-2026-12-14.md) · [P354](A00-P354-RUST-LIBP2P-QUIC-INTEROP-DIRECTIONAL-RESULTS-2026-12-14.md).

O P259 já comparou os membros-fonte de `serde` e `serde_core` com os pins (30/30 e 24/24); a falha de `cargo package` por dependências yanked não apaga esse resultado, mas a reprodução integral dos archives continua sem demonstração. Para `ring`, a geração local dos 106 arquivos é plausível pelos indícios de P242, sem log ou recibo do publicador. Esses pontos são proveniência parcial, não prova dinâmica nem razão isolada para selecionar/rejeitar um candidato. [P259](A00-P259-LOCK-YANKED-ARCHIVE-SOURCE-COMPARISON-2026-12-13.md) · [P242](A00-P242-RING-0.17.14-PUBLICATION-PATH-2026-12-13.md).

## Gates comuns ainda abertos

| Gate | Estado observado | Evidência necessária |
|---|---|---|
| **Escopo G1 e papéis** | P293/P378 são propostas; D1–D8 e o papel que o primeiro incremento vai testar não foram aceitos como decisão normativa. | Revisão do titular, congelamento dos requisitos eliminatórios e aplicação por papel. P408 também é rascunho; pesos e escala não foram aprovados. |
| **Laboratório P35** | Não aceito. O recheck read-only encontra apenas `docker-desktop` no WSL; o firewall está habilitado, mas a ação padrão de saída aparece como `NotConfigured`, e as verificações anteriores não provaram política efetiva de egress correlacionável. | Ambiente descartável, pin/imagem e mounts controlados, e bloqueio de saída demonstrável antes de executar entrada candidata; recibo reproduzível. [P340–P343](A00-P343-P35-LOCAL-ISOLATION-INVENTORY-2026-12-14.md).
| **Execução comparativa** | Nenhum candidato foi compilado, testado ou interopado neste workspace; a evidência citada é leitura estática, CI upstream ou desenho de teste. | Executar P292 por pin/perfil no P35 aceito e guardar hashes, comandos, toolchain, logs e limitações.
| **Licenças e proveniência** | SBOMs e várias comparações source/archive existem, mas permanecem gaps por perfil e revisão legal/distributiva incompleta. O próprio repositório público não tem licença detectada. | Fechar proveniência material para cada artefato escolhido; revisão jurídica/independente; decisão do titular sobre titularidade e escopo de licença do Ideal Mesh. [P289](A00-P289-PUBLIC-REPO-LICENSING-DECISION-2026-12-14.md).
| **Matriz, ADR e revisão independente** | Todas as células continuam N/D; ADR-0005 aprova o processo, não a tecnologia. | Aprovar os critérios, avaliar evidência comparável por papel, resolver vetos e registrar candidato/composição/fallback em ADR com revisão independente.

## Próxima sequência recomendada

1. Revisar D1–D8 de G1 e confirmar quais papéis entram na primeira comparação; não tratar FIPS, Freenet e rust-libp2p como substitutos equivalentes.
2. Revisar ou corrigir escala, pesos e gates propostos em P408, sem atribuir notas antes da aprovação.
3. Obter uma bancada P35 aceita; o host atual ainda não satisfaz a evidência exigida.
4. Só então executar os casos P292 necessários para os papéis aprovados e submeter licença/segurança a revisão independente.
5. Decidir seleção ou composição e fallback em ADR antes de importar código para o núcleo.

O workspace Ideal Mesh continua contendo apenas `tools/mesh-architecture`; o snapshot v0.9 marca os componentes planejados. O G0 da ferramenta de governança tem CI Linux documentada em P358, mas isso não valida candidato ou laboratório P35. [P304](A00-P304-IDEAL-MESH-RUNTIME-BOUNDARY-2026-12-14.md) · [P358](G0-P358-GITHUB-ACTIONS-G0-CI-RESULT-2026-12-14.md).

## Limites

Rebaseline feito por leitura dos registros locais e comandos read-only do host. Não consultei branches móveis nem páginas de release nesta etapa; os pins e resultados de upstream são os registrados nos relatórios referenciados. Não rodei builds, testes, scripts, instaladores, benchmarks, tráfego ou candidatos. Não alterei host, firewall, permissões, SPEC, ADR, snapshot ou código. Gate A00 continua **PENDENTE**.

## Addendum P420 — posição dos pins entre releases públicos

Na rechecagem de 15/12/2026, as páginas oficiais dos três upstreams exibiam os pins P292 como seus releases mais recentes: FIPS v0.5.3, Freenet v0.2.177 e rust-libp2p v0.57.1. Os commits descascados/resolvidos das tags coincidem com os SHAs completos registrados no P292. A ressalva deste P409 está, portanto, resolvida somente quanto à posição entre releases publicados; main/master, execução, notas e seleção continuam fora desta verificação. [P420](A00-P420-UPSTREAM-LATEST-RELEASE-PIN-RECHECK-2026-12-15.md).
