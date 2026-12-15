# A00 P408 — proposta de pontuação da matriz por papel

Data: 15/12/2026. **Rascunho para revisão do titular; não aprovado como critério normativo.** Não atribui notas, não seleciona candidato e não autoriza integração.

## Objetivo, escopo e aceite

**Objetivo:** transformar a matriz existente em um método de avaliação reproduzível sem comparar projetos que cobrem camadas diferentes como se fossem substitutos diretos.

**Escopo:** cabeçalhos e pesos atuais de `docs/audit/MATRIZ.md`, separação de papéis em P293/P378, requisitos de Gate A00 em P291/P292 e estado do laboratório P35. A leitura do workspace confirma que `Cargo.toml` inclui somente `tools/mesh-architecture`; não existe runtime Ideal Mesh para avaliar. O checkout FIPS consultado continua no pin `f4a5b4a8e61e340e6be7551608109a5c399f8353`; a leitura de `HandshakeRateLimiter::start_handshake` e seus testes é estática, sem execução.

**Riscos:** um total ponderado pode esconder um veto de segurança/licença; pontuar documentação como comportamento observado cria falsa equivalência; aplicar a mesma soma a candidatos de transporte, overlay e armazenamento de contratos induz um ranking sem sentido.

**Interfaces afetadas:** somente a proposta de critérios e os documentos de auditoria. Nenhum código, dependência, perfil de produto, SPEC, ADR ou snapshot é alterado.

**Aceite deste rascunho:** explicitar escala, tratamento de evidência ausente, comparação por papel e vetos, mantendo todos os candidatos sem nota até revisão humana dos critérios e dos requisitos G1.

## Evidência de partida

A tabela existente declara pesos Segurança 25, Descentralização 20, Rust 15, Interop 15, Desempenho 10, Licença 10 e Manutenção 5, que somam 100. Ela não define âncoras de pontuação nem quando um candidato pode receber nota. P293 já diferencia os papéis: FIPS como daemon/roteamento IP, rust-libp2p como biblioteca de transporte/Swarm, e Freenet como rede de serviços/contratos; P378 recomenda avaliação por camada, sem ranking agregado. [Matriz atual](../audit/MATRIZ.md) · [P293](A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md) · [P378](A00-P378-G1-SCOPE-RECOMMENDATION-DRAFT-2026-12-14.md).

No estado observado, todas as células seguem N/D. O host atual lista apenas `docker-desktop` no WSL; os perfis Windows Firewall estão habilitados, mas `DefaultOutboundAction=NotConfigured`, e as verificações anteriores não demonstraram uma política efetiva de egress correlacionável. Isso não satisfaz o aceite P35. [P341](A00-P341-P35-WINDOWS-FIREWALL-BLOCK-RULE-RECONCILIATION-2026-12-14.md) · [P342](A00-P342-P35-WFP-AUDIT-READABILITY-RECHECK-2026-12-14.md) · [P343](A00-P343-P35-LOCAL-ISOLATION-INVENTORY-2026-12-14.md).

## Método proposto para revisão

1. **Uma ficha por papel, pin e perfil.** Comparar diretamente só implementações do mesmo papel e com requisitos G1 equivalentes. FIPS, Freenet e rust-libp2p podem compor camadas distintas; não produzir vencedor global somando suas notas. Marcar `N/A` apenas quando o requisito estiver explicitamente fora do papel aprovado. Se o perfil exigir a capacidade e ela faltar, registrar falha, não `N/A`.
2. **Preservar os pesos como proposta.** Os pesos atuais somam 100, mas permanecem provisórios até o titular aprovar escopo G1, critérios eliminatórios e sua aplicação por papel. Não renormalizar pesos nem calcular total enquanto isso não estiver definido.
3. **Usar âncoras comuns de 0 a 5, após aprovação:**
   - **0 — falha demonstrada:** evidência direta de que o candidato viola um requisito obrigatório do perfil.
   - **1 — lacuna crítica:** requisito essencial não atendido sem caminho de mitigação validado.
   - **2 — parcial:** atende parte do critério, mas depende de adaptação substancial ou tem lacunas materiais.
   - **3 — atende:** satisfaz o requisito aprovado com evidência reproduzível no pin e perfil avaliados.
   - **4 — forte:** atende com margem demonstrada em evidência comparável e repetível.
   - **5 — excede:** supera um limite de aceitação definido antes da medição, com resultado independente e repetível.
4. **Manter `N/D` distinto de zero.** Usar `N/D` quando fonte, execução, alvo, critério ou revisão ainda não permite concluir. Análise estática, CI upstream, teste-fonte não executado e inferência não sustentam nota 3 ou superior. Informar a evidência e suas limitações em cada célula.
5. **Aplicar gates antes do total.** Um total ponderado não pode compensar falha em requisito obrigatório, risco crítico sem mitigação, incompatibilidade de licença para a distribuição pretendida, ausência de pin/perfil reproduzível, laboratório P35 não aceito para execução ou falta de revisão independente. Registrar esses estados como bloqueios; não converter desconhecido em aprovação.
6. **Comparar desempenho somente dentro do mesmo papel e bancada.** Fixar hardware, cargas, repetições e limites antes de medir, conforme P292. Não combinar latência de rede de contratos, throughput de overlay e custo de relay em uma pontuação única.

## Consequência para a matriz

Este rascunho não muda os pesos, notas, candidatos inventariados ou decisão. A matriz continua integralmente N/D e Pendente. Antes de pontuar, o titular precisa revisar o escopo G1 D1–D8 e aprovar pesos, gates e papéis comparados; revisores independentes precisam validar segurança/licença. Execuções continuam condicionadas à aceitação de P35. ADR-0005 permanece processo de auditoria, sem seleção técnica.

## Limites e próximos passos

P408 melhora a proposta de método, mas não completa Gate A00. O host não foi alterado nem elevado; nenhum candidato, build, teste, script ou tráfego foi executado. O repositório Ideal Mesh continua sem runtime, e nenhuma conclusão de segurança ou prontidão decorre desta leitura.

Próximo passo revisável: titular aprovar ou corrigir os papéis de G1 e esta escala/gates; em paralelo, disponibilizar uma bancada P35 cuja política efetiva de egress e recibo sejam verificáveis. Somente após esses passos pode-se aplicar a matriz por perfil e preparar ADR de seleção.

## Referências

- [P291 — prontidão A00](A00-P291-GATE-READINESS-REBASELINE-2026-12-14.md) e [P292 — plano comparativo](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
- [P293 — papéis e aceite G1](A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md) e [P378 — proposta G1](A00-P378-G1-SCOPE-RECOMMENDATION-DRAFT-2026-12-14.md).
- [P35 — bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) e [ADR-0005](../adr/0005-audit-before-core.md).
