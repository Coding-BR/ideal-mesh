# A00 P293 — contrato de aceite proposto para G1

Data: 14/12/2026. **Proposta de rastreabilidade; não altera a especificação normativa.** Nenhum candidato foi selecionado e nenhum teste, build ou benchmark foi executado. Gate A00 permanece PENDENTE.

## Objetivo e escopo

Converter as exigências existentes do Ideal Mesh em critérios observáveis para o primeiro protótipo autenticado G1, e separar lacunas de decisão do titular. O recorte é identidade e sessão autenticada entre peers, daemon/API local e operação em laboratório. Não cobre pagamentos, módulos de hospedagem, VPN para usuários, exposição pública nem controle de máquinas.

A v0.9 coloca a auditoria comparativa antes do núcleo e define G1 como protótipo de identidade/transporte autenticados em laboratório. A v0.8 exige autenticação, E2EE para dados privados, isolamento, chaves locais e testes negativos de autenticação/isolamento antes de exposição pública. A v0.7 acrescenta o marco M1 de dois PCs e smartphone em LAN, descoberta local, rejeição de peer inválido e teste de replay. Esses requisitos são a base; os critérios abaixo são uma proposta para revisão, não uma decisão incorporada.

## Rastreabilidade dos requisitos existentes

| ID proposto | Requisito vigente | Fontes | Estado da definição para G1 |
|---|---|---|---|
| **G1-REQ-01** | Estabelecer identidade verificável e sessão autenticada entre peers autorizados; peer inválido não obtém sessão. | [SPEC v0.9](../SPEC-v0.9.md), [SPEC histórica v0.7 — M1](../historico/SPEC-v0.7.txt), [SECURITY](../../SECURITY.md) | Objetivo explícito. Identidade de usuário, dispositivo ou serviço e o ritual de confiança inicial ainda não estão escolhidos. |
| **G1-REQ-02** | Proteger dados privados com criptografia autenticada; nunca recuar silenciosamente para plaintext; E2EE quando intermediários participarem. | [SPEC v0.8](../SPEC-v0.8.md), [SECURITY](../../SECURITY.md), [SPEC histórica v0.7 — §08](../historico/SPEC-v0.7.txt) | Princípio explícito. Faltam classes de dado, perfil criptográfico selecionado e evidência de captura/rejeição para cada modo G1. |
| **G1-REQ-03** | Impedir replay e downgrade; validar identidade e integridade antes de aceitar dados. | [SECURITY](../../SECURITY.md), [SPEC histórica v0.7 — §08](../historico/SPEC-v0.7.txt), [P207](A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md) | Princípio explícito; a semântica e os vetores de aceite continuam em aberto conforme P207. |
| **G1-REQ-04** | Limitar o daemon à menor autoridade necessária; autenticar IPC local, autorizar operações e não expor listener público por padrão. | [SPEC histórica v0.7 — §03](../historico/SPEC-v0.7.txt), [SECURITY](../../SECURITY.md) | Intenção explícita. ACL por operação, identidade do processo, permissões e perfil de listener de G1 ainda não estão definidos em contrato verificável. |
| **G1-REQ-05** | Manter chaves no dispositivo, separar funções, não registrá-las em logs e prever rotação/revogação. | [SECURITY](../../SECURITY.md), [SPEC histórica v0.7 — §§03, 05, 08](../historico/SPEC-v0.7.txt), [P13](A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md) | Princípios explícitos. Armazenamento por SO, recuperação e efeito de revogação em peer offline exigem decisão e teste próprios. |
| **G1-REQ-06** | Não depender de VPS, cadastro central ou telemetria remota obrigatória; primeiro contato pode usar peer acessível, convite ou descoberta local. | [ADR-0001](../adr/0001-foundation.md), [SPEC histórica v0.7 — §§01, 04, 08](../historico/SPEC-v0.7.txt), [SECURITY](../../SECURITY.md) | Restrição explícita. O método de bootstrap que G1 vai implementar e os destinos de rede permitidos no laboratório não estão escolhidos. |
| **G1-REQ-07** | Não prometer anonimato; reduzir coleta e registrar apenas diagnósticos redigidos, sem segredos ou identidade operacional em artefatos públicos. | [SECURITY](../../SECURITY.md), [SPEC histórica v0.7 — §08](../historico/SPEC-v0.7.txt) | Limite explícito. Campos, retenção e egress permitidos no protótipo ainda precisam de inventário verificável. |
| **G1-REQ-08** | Não expor publicamente antes de testes negativos de autenticação/isolamento e revisão humana. | [SPEC v0.8](../SPEC-v0.8.md), [SPEC histórica v0.7 — §§08, 13](../historico/SPEC-v0.7.txt), [AGENTS.md](../../AGENTS.md) | Portão explícito. O conjunto mínimo de testes e o perfil de exposição ainda não estão congelados. |
| **G1-REQ-09** | Medir disponibilidade, latência, vazão, CPU, memória e reconexão sob ambiente declarado. | [SPEC histórica v0.7 — §04](../historico/SPEC-v0.7.txt) | Métricas indicadas, sem limites de aceitação. Não podem pontuar candidatos até limites e carga serem aprovados antes da medição. |

## Proposta de critérios observáveis

Os seguintes critérios são candidatos a gate G1 e só devem ser tornados normativos depois de revisão humana do escopo e das decisões pendentes.

| ID | Critério proposto | Evidência de aceite | Bloqueio |
|---|---|---|---|
| **P293-G1-01** | Dois peers no perfil e plataforma declarados estabelecem sessão autenticada e identificam o peer e o perfil negociado. | Recibo reproduzível associado a SHAs, toolchain, configuração e ambiente; resultado registrado em cada lado. | Sessão sem identidade verificável, perfil ambíguo ou evidência não reproduzível. |
| **P293-G1-02** | Peer desconhecido, identidade errada, assinatura/tag inválida e negociação incompatível são recusados antes de entregar payload de aplicação. | Resultado negativo por caso, estado antes/depois e captura limitada ao laboratório mostrando ausência de payload aceito. | Qualquer sessão ou entrega de payload após falha de autenticação/integridade. |
| **P293-G1-03** | Falha de handshake, falta de suporte ou erro de configuração não faz fallback para comunicação em claro. | Matriz por transporte/perfil com saída observável e teste negativo; modo de transporte permitido explicitado. | Fallback implícito, perfil inseguro ativável sem decisão ou caminho não exercitado. |
| **P293-G1-04** | Replay, concorrência, troca de epoch/reconexão e downgrade obedecem à semântica aprovada para G1. | Vetores determinísticos de P207 atualizados com a decisão de janela/ordenação; executar em todos os alvos declarados. | Critério continua indefinido, teste só de compilação ou duplicata aceita no escopo que a política promete rejeitar. |
| **P293-G1-05** | Processo local sem autorização não lê segredo, não abre sessão nem invoca operação privilegiada; listener remoto permanece desabilitado por padrão. | Testes negativos por operação e inspeção de sockets/ACL no perfil de G1; mudança de estado exige concessão explícita. | Acesso sem identidade/ACL, listener inesperado ou segredo em log/erro. |
| **P293-G1-06** | O perfil de laboratório não envia telemetria remota por padrão e não inclui dado real nos recibos. | Inventário de egress e captura em rede de teste, com logs e artefatos revisados para redaction. | Egress não documentado, coleta padrão ou artefato contendo identidade operacional/segredo. |
| **P293-G1-07** | Parada, revogação e rotação seguem o contrato aprovado e não deixam permissões temporárias ativas além da política. | Cenários de peer online/offline, readback do estado e confirmação de encerramento; critérios temporais definidos antes de executar. | Efeito de revogação desconhecido ou sessão/permissão persistente fora da política. |

Esses critérios não substituem a matriz P292: eles definem o comportamento que o Ideal Mesh quer demonstrar; P292 organiza a leitura dos candidatos por perfil e risco. Testes upstream não provam automaticamente um requisito do produto.

## Decisões de produto ainda necessárias

**Atualização P378 (14/12/2026):** há um rascunho não vinculante para D1–D8 em [A00-P378](A00-P378-G1-SCOPE-RECOMMENDATION-DRAFT-2026-12-14.md). Ele propõe dois peers em bancada Linux x86_64 isolada e separa M1/smartphone de G1 e daemon/SDK de G2. A SPEC não foi alterada; a revisão do titular segue pendente.

| Decisão | Ambiguidade encontrada | Opções que podem ser avaliadas, sem recomendação vinculante | Artefato a atualizar após decisão |
|---|---|---|---|
| **D1 — tamanho e participantes do G1** | v0.9 diz dois dispositivos; M1 v0.7 diz dois PCs e smartphone. | Mínimo de dois peers em PC; ou marco M1 completo com terceiro peer smartphone; manter a diferença como fases explicitamente distintas. | SPEC/roadmap e P292/P35. |
| **D2 — alvo do primeiro ensaio** | P25/P35 fixa Linux x86_64 como referência de bancada, não como suporte de produto; v0.7 cita vários perfis Full/Router/Edge. | Linux x86_64 isolado para primeiro G1; ou matriz adicional de OS/arquitetura já no gate. | Perfil G1, P35 e recibo. |
| **D3 — confiança inicial** | A especificação permite peer acessível, convite ou descoberta local, sem escolher bootstrap/pairing e verificação fora de banda. | Convite autenticado, pareamento local com confirmação, ou chave pré-provisionada em fixture; documentar como confiança é verificada e revogada. | Contrato de identidade, bootstrap e ameaça. |
| **D4 — transporte e intermediários** | Há propostas de QUIC/TCP/Noise/TLS e relays voluntários, mas G1 não escolhe combinação nem inclui relay. | LAN direta sem relay na primeira sessão; ou teste de E2EE com relay em fase separada. Registrar qualquer exclusão. | ADR de protocolo e casos de P292. |
| **D5 — fronteira local do daemon** | IPC autenticado e ACL por operação são desejados; não existem permissões G1 enumeradas. | Listar operações mínimas e principal local autorizado, regras de concorrência, listeners e caminho de concessão/revogação. | Contrato IPC/capacidades. |
| **D6 — ameaça e dados do ensaio** | v0.7 lista peers/relays maliciosos e observadores ativos, mas escopo de G1 e dados privados permitidos não estão delimitados. | Fixtures sintéticas e peer adversarial no laboratório; declarar componentes fora do escopo (ex.: endpoint comprometido) sem prometer proteção contra eles. | Threat model e plano de teste. |
| **D7 — desempenho e disponibilidade** | As métricas estão listadas, mas não há hardware, carga, repetição ou limite alvo aprovado. | Deixar benchmarks sem pontuação no G1; ou aprovar limites e cenário antes da execução. | Critérios de produto e protocolo de benchmark. |
| **D8 — exposição pública** | O gate de segurança impede release antes de testes/revisão, mas não define quais resultados autorizam a próxima fase. | Manter G1 estritamente em laboratório até fechar D1–D7, suites negativas, revisão humana e decisão A00. | Gate/release ADR. |

A diferença de plataformas merece atenção: o perfil Linux x86_64 P25/P35 é apenas baseline reprodutível para comparar fontes; não resolve se o marco M1 deve incluir smartphone ou quais plataformas contam como suporte. Não promover o perfil de bancada a requisito do produto por inferência.

## Separação dos candidatos por camada

| Referência P292 | Camada que pode informar | O que a evidência dos candidatos não substitui no G1 |
|---|---|---|
| FIPS `v0.5.3` | Daemon/roteamento IP e transporte; casos focados incluem replay e rekey. | Especificação de identidade/IPC do Ideal Mesh, contrato de capacidades e política final de pareamento; P292 ainda exige casos runtime ARM32 e multi-peer. |
| Freenet `v0.2.177` | Rede de serviços/contratos e comportamento de bootstrap/update do próprio projeto. | Roteamento IP genérico ou contrato de identidade/daemon do Ideal Mesh; P149 permanece aberto e a topologia não é substituta direta. |
| rust-libp2p `v0.57.1` | Biblioteca de transporte/Swarm, com perfil Noise+QUIC e Relay a validar. | Daemon completo, política de acesso local, Mesh Names, armazenamento/recuperação de identidade e acceptance do produto. |

Os papéis não são intercambiáveis. A validação continua N/D para escolha do Ideal Mesh; os três pins apenas ajudam a avaliar componentes/camadas. Não há base para ranking agregado.

## Sequência e limites

1. Revisar D1–D8 e aprovar o escopo de G1 como responsável pelo produto.
2. Converter somente decisões aceitas em contrato normativo/ADR; preservar opções não escolhidas como histórico.
3. Atualizar critérios P207/P292 e a bancada P35 de acordo com esse contrato.
4. Após fechamento A00 e aprovação humana, executar o menor ensaio em laboratório descartável e gerar recibo; nenhum passo de execução foi realizado nesta análise.

**Conclusão:** já há princípios normativos suficientes para bloquear plaintext silencioso, peer inválido, privilégio excessivo e egress remoto padrão. Ainda não há contrato G1 suficientemente fechado para selecionar, pontuar ou aprovar um candidato nem para afirmar o marco M1 concluído. Sem mudança de código, dependências, snapshots, ADRs, notas ou arquitetura. Gate A00 PENDENTE.

## Referências

- [SPEC v0.9](../SPEC-v0.9.md), [SPEC v0.8](../SPEC-v0.8.md), [histórico normativo v0.7](../historico/SPEC-v0.7.txt).
- [SECURITY](../../SECURITY.md), [ADR-0001](../adr/0001-foundation.md), [ADR-0004](../adr/0004-native-rust.md), [ADR-0005](../adr/0005-audit-before-core.md).
- [P13 — requisitos de identidade](A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md), [P207 — anti-replay](A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md).
- [P35 — perfis host/alvo e bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md), [P292 — validação comparativa](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).

## Addendum P416 — separar IPC de G2 do socket de peer em G1

P378 D5 alinha-se à SPEC v0.9 ao deixar daemon, SDK, políticas e IPC geral para G2; a menção a daemon/API em G1 e os critérios de ACL/IPC em G1-REQ-04/P293-G1-05 permanecem propostas que precisam ser faseadas, não devem antecipar a norma. Ao mesmo tempo, P378 D4 prevê conexão direta em LAN: a frase “não abre listener remoto” em D5 precisa significar ausência de serviço público/IPC, não proibição de qualquer socket de transporte peer-a-peer. Recomenda-se permitir somente o socket estritamente necessário, restrito à rede interna P35, sob configuração explícita e durante o ensaio; bloquear binds públicos, listeners de controle e egress WAN. D3 ainda precisa definir a lista sintética de identidades autorizadas; D6 não pode congelar vetores de replay/downgrade até fechar P207. Revisão estática, sem mudança normativa, listener, teste ou build; Gate A00 e P35 continuam pendentes. [P416](A00-P416-G1-D5-FOREGROUND-AND-PEER-SOCKET-SCOPE-2026-12-15.md).

## Addendum P418 — fixture de autorização não fecha o onboarding

Para D3, uma fixture futura pode carregar duas identidades/chaves sintéticas e um allowlist explícito `peer_id → chave pública` exclusivo do ensaio; a prova positiva observa sessão/payload do peer allowlisted, enquanto a negativa usa chave criptograficamente válida ausente da lista e exige que nenhum payload de aplicação seja aceito. Identidade declarada incompatível e mensagem adulterada são falhas separadas. Chaves conhecidas em teste público não são segredos nem podem ser reutilizadas. Isso torna `P293-G1-01/02` testáveis para o perfil de fixture, mas não decide onboarding, pareamento ou recuperação do produto. Para D6, preparar entradas não determina os resultados esperados: janela/reordenação, salto/overflow, atualização pós-AEAD, concorrência, epoch/drain/restart e downgrade continuam decisões P207. Proposta documental, sem mudança normativa, teste ou build; Gate A00/P35 continuam pendentes. [P418](A00-P418-G1-FIXTURE-TRUST-AND-REPLAY-VECTORS-DRAFT-2026-12-15.md).
