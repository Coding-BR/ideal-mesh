# A00 P378 — recomendação de escopo mínimo para G1 (rascunho)

Data: 14/12/2026. **Proposta para revisão do titular; ainda não é decisão normativa.** Não altera o Gate A00, não seleciona candidato e não inicia implementação.

## Objetivo, escopo e aceite

**Objetivo:** transformar as oito ambiguidades D1–D8 de P293 numa recomendação concreta para que o titular possa aceitar ou ajustar o primeiro marco G1.

**Escopo:** especificações v0.8/v0.9, marco M1 histórico v0.7, P293 e inventário estático do workspace atual. Não reavalia candidatos, não escolhe protocolo/criptografia e não propõe mudança de código.

**Risco:** um G1 menor pode ser confundido com suporte final e deixar de fora smartphone, relays, bootstrap de usuários e disponibilidade em outras plataformas. O rascunho marca cada exclusão como fase posterior, sem removê-la do produto.

**Interfaces afetadas:** apenas planejamento e documentação de aceite. Nenhuma interface do runtime existe hoje; nenhuma dependência, chave, confiança ou arquitetura foi alterada.

**Aceite deste rascunho:** apresentar uma proposta para cada D1–D8, explicar o vínculo com a norma vigente, registrar o que fica fora do primeiro marco e deixar a revisão do titular como pré-condição para qualquer atualização normativa.

## Recomendação resumida

Começar G1 com **dois peers em Linux x86_64, numa bancada isolada, usando identidades de teste pré-provisionadas e conexão direta em LAN**, sem relay, serviço em segundo plano, cadastro central, telemetria remota ou exposição pública. G1 demonstraria sessão autenticada e rejeição de peer inválido. Smartphone e descoberta local completa ficam para o marco M1 posterior; daemon, SDK e políticas locais ficam em G2, conforme a sequência explícita da v0.9.

Linux x86_64 é somente o primeiro perfil de laboratório. Essa recomendação não declara suporte de produto nem aceita o host P35 atualmente pendente.

## Resolução proposta para D1–D8

| Decisão | Proposta para revisão | Motivo e limite |
|---|---|---|
| **D1 — peers** | Dois PCs/peers para G1. Acrescentar smartphone e descoberta local ao M1 posterior. | Entrega um primeiro ensaio de identidade e transporte sem tratar o objetivo histórico M1 como cumprido. |
| **D2 — plataforma** | Linux x86_64 na primeira bancada isolada. | Reaproveita o perfil comparativo P25/P35; não implica suporte apenas a Linux nem resolve a aceitação da bancada P35. |
| **D3 — confiança inicial** | Usar duas identidades e chaves sintéticas pré-provisionadas como fixtures autenticadas; excluir onboarding e recuperação de usuário do G1. | Permite avaliar handshake e rejeição de identidade sem inventar bootstrap nem fixar algoritmo antes de A00. A fixture e a origem de confiança ainda precisam de especificação revisada. |
| **D4 — transporte** | Conexão direta numa LAN virtual isolada, sem relay, NAT traversal ou saída à Internet. | Isola identidade, autenticação, confidencialidade e replay do problema de alcançar redes externas. Transporte e biblioteca continuam por escolher no ADR posterior. |
| **D5 — processo local** | G1 roda como processo Rust em foreground iniciado pelo usuário; sem daemon, serviço de SO ou IPC. Deixar daemon, SDK, ACL e políticas para G2. | A v0.9 coloca explicitamente daemon/SDK/políticas em G2. O processo não abre listener remoto; operações de G1 limitam-se ao ensaio de conexão. |
| **D6 — dados e ameaças** | Usar payloads sintéticos e um peer adversarial controlado para identidade desconhecida, mensagem adulterada, replay e negociação incompatível. | Não usar chaves, contas ou dados pessoais reais. Endpoint comprometido e adversário com controle dos dois hosts ficam fora do que G1 pode provar. |
| **D7 — desempenho** | Registrar latência, vazão, CPU, memória e reconexão como observações; sem limiar de aprovação ou pontuação de candidato nesta fase. | Limites só podem virar critérios após hardware, carga e repetições serem definidos antes da medição. Segurança funcional continua eliminatória. |
| **D8 — exposição** | Manter G1 em laboratório descartável; nenhum release público, serviço público ou participante externo. | Só reconsiderar exposição após suites negativas, revisão humana independente e gates próprios do produto. |

### Precisão P416 — socket de transporte versus serviço público

A redação D5 precisa esclarecer que não haverá serviço público, daemon ou IPC geral. D4 prevê conexão direta entre peers e pode exigir um socket de transporte alcançável na rede interna P35 durante o ensaio; a fixture precisa especificar essa exceção, negar binds públicos e não permitir egress WAN. Ela não escolhe a biblioteca ou o protocolo. [Análise P416](A00-P416-G1-D5-FOREGROUND-AND-PEER-SOCKET-SCOPE-2026-12-15.md).

## Critérios que a proposta preserva

O perfil precisa demonstrar identidade do peer antes de aceitar payload, recusa de identidade desconhecida, integridade/autenticação das mensagens, rejeição de replay e downgrade conforme uma semântica aprovada, e ausência de fallback para plaintext. A captura de rede de teste deve permitir confirmar que o payload sintético não está em claro. Nenhum desses critérios é resultado de teste: são requisitos para um plano posterior.

As fontes atuais têm uma diferença de sequência que esta proposta mantém visível: a v0.8 descreve comunicação autenticada entre dois dispositivos e daemon/API antes da exposição pública; a v0.9 separa G1 (identidade/transporte autenticados) de G2 (daemon, SDK e políticas); o M1 histórico v0.7 inclui dois PCs e smartphone. Se o titular quiser daemon/API dentro de G1, D5 precisa ser alterada antes de atualizar a norma.

## Relação com a escolha de candidatos

Manter avaliação por camada, sem ranking agregado: FIPS informa o papel de VPN/daemon e ainda requer validação dos riscos de replay/rekey; rust-libp2p é baseline de transporte e exige fechar interoperabilidade/configuração; Freenet é referência de rede de serviços e permanece bloqueado pelos critérios P149 do bootstrap. Nenhum dos três está escolhido. A aprovação do escopo G1 não substitui Gate A00, avaliação de licença, ADR de seleção ou revisão humana.

## Estado do workspace e próximos passos

O workspace atual contém somente o membro Rust `tools/mesh-architecture`; não contém daemon ou runtime de rede. Os nós do snapshot `v0.9` estão `planned`. Portanto, este rascunho não autoriza começar integração de candidato.

1. O titular revisa e aceita ou ajusta D1–D8.
2. Após essa decisão, atualizar P293, P207/P292/P35 e a SPEC/ADR afetadas; preservar o texto normativo anterior no histórico.
3. Fechar Gate A00, decisão de licença e revisão humana independente.
4. Aceitar a bancada isolada antes de executar qualquer candidato; só então aprovar o menor incremento Rust de G1 e seus testes.

Até lá, a proposta é não vinculante. Não houve teste, build, benchmark, alteração de snapshot/ADR/SPEC ou seleção de candidato. Gate A00 permanece PENDENTE.

## Referências

- [SPEC v0.8](../SPEC-v0.8.md) e [SPEC v0.9](../SPEC-v0.9.md).
- [P293 — rastreabilidade e decisões D1–D8](A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md).
- [P292 — plano de validação comparativa](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) e [P35 — bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md).
- [ADR-0005 — auditoria antes do núcleo](../adr/0005-audit-before-core.md) e [snapshot v0.9](../../architecture/snapshots/v0.9.json).
