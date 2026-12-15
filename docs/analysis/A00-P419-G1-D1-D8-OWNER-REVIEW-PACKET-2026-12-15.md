# A00 P419 — folha de revisão do titular para D1–D8 de G1

Data: 15/12/2026. **Resumo para decisão; não normativo e ainda não aprovado.** Não altera a SPEC, não seleciona candidato e não autoriza implementação ou execução.

## Decisão solicitada

Revisar as oito propostas abaixo e aprovar, ajustar ou rejeitar cada uma. Uma resposta pode referir-se aos IDs D1–D8. Até haver decisão explícita, P378/P293 continuam propostas e o Gate A00 permanece pendente.

## Proposta consolidada

| ID | Proposta atual para G1 | Limite ou decisão ainda necessária |
|---|---|---|
| **D1 — peers** | Dois peers no primeiro ensaio; smartphone e descoberta local completa ficam para M1 posterior. | Confirmar se o primeiro aceite de identidade/transporte exige somente dois peers. |
| **D2 — plataforma** | Linux x86_64 como perfil de bancada, sem declarar suporte do produto. | Confirmar o perfil; isso não aceita o host P35, que continua pendente. |
| **D3 — confiança inicial** | Duas identidades sintéticas pré-carregadas e allowlist test-only peer_id → chave pública; peer com chave válida fora da lista não pode entregar payload. | Aprovar apenas como fixture de ensaio; onboarding, pareamento, recuperação e chaves de produto continuam fora. |
| **D4 — transporte** | Conexão direta entre peers na LAN interna isolada, sem relay, NAT traversal ou WAN. | Confirmar esse limite de rede; biblioteca e protocolo continuam sem escolha. |
| **D5 — processo e socket** | Processo foreground; sem daemon, serviço do SO, SDK, control socket ou IPC geral em G1. Permitir somente o socket peer-a-peer necessário, explicitamente configurado e restrito à rede interna da bancada. | Confirmar fronteira G1/G2; binds públicos/wildcard, listeners de controle e egress WAN permanecem proibidos. |
| **D6 — dados e ameaças** | Payload sintético e casos de peer desconhecido, identidade/chave incompatíveis e mensagem adulterada. Preparar duplicata, reordenação, saltos, concorrência, epochs e downgrade como vetores, sem lhes atribuir resultado de aceite. | A semântica de replay/downgrade depende das decisões normativas P207; endpoint comprometido fica fora da prova G1. |
| **D7 — desempenho** | Registrar latência, vazão, CPU, memória e reconexão como observações, sem limiar ou pontuação nesta fase. | Antes de qualquer benchmark, definir hardware, carga e repetições; não usar resultado para ranquear candidatos enquanto P408 não for aprovado. |
| **D8 — exposição** | Manter o ensaio em laboratório; sem release público, serviço público ou participante externo. | Exposição futura depende de suites negativas, revisão humana independente e gates próprios do produto. |

As propostas mantêm a sequência da SPEC v0.9, que coloca daemon/SDK/políticas em G2. A frase de P378 D5 sobre “não abrir listener remoto” deve ser lida junto da precisão P416: o socket interno de transporte do peer pode ser necessário, mas não equivale a serviço público ou IPC. A fixture de D3 segue P418 e não resolve onboarding. Vetores de D6 continuam sem resultado esperado até P207 ser decidido.

## O que a decisão não fecha

- **A00:** continuam pendentes a avaliação por papel, pesos/gates P408, licenças/proveniência e revisão independente.
- **P35:** a bancada ainda não foi aceita; este resumo não autoriza executar candidatos ou abrir sockets.
- **Seleção e implementação:** nenhum candidato foi escolhido; não importar código candidato nem adicionar dependências de produção antes do fechamento A00.
- **Norma:** somente decisões explicitamente aceitas devem ser incorporadas depois à P293, P207/P292/P35 e aos documentos normativos pertinentes, preservando o histórico.

## Base documental

[P378 — proposta D1–D8](A00-P378-G1-SCOPE-RECOMMENDATION-DRAFT-2026-12-14.md) · [P293 — rastreabilidade G1](A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md) · [P416 — escopo de D5](A00-P416-G1-D5-FOREGROUND-AND-PEER-SOCKET-SCOPE-2026-12-15.md) · [P418 — confiança de fixture e vetores D6](A00-P418-G1-FIXTURE-TRUST-AND-REPLAY-VECTORS-DRAFT-2026-12-15.md) · [P207 — decisões anti-replay](A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md) · [P408 — matriz](A00-P408-ROLE-ALIGNED-MATRIX-SCORING-DRAFT-2026-12-15.md) · [P409 — gates A00](A00-P409-PRIORITY-CANDIDATES-GATE-READINESS-REBASELINE-2026-12-15.md).

Não houve alteração de código, SPEC, ADR, snapshot, dependência ou pontuação. Nenhum teste, build, benchmark ou candidato foi executado.

### Complemento P435

Para decidir D6, a [proposta anti-replay P435](A00-P435-G1-REPLAY-POLICY-DECISION-DRAFT-2026-12-15.md) apresenta alternativas e observações condicionais. A aprovação de D6 permanece pendente.
