# A00 P435 — proposta de decisão anti-replay para G1

Data: 15/12/2026. **Proposta para revisão do titular.** D6/P207 seguem pendentes. Os resultados abaixo são condicionais à aprovação e à compatibilidade com o protocolo escolhido. Nenhum candidato foi selecionado ou executado.

## Escolhas para revisão

| Questão | Recomendação para G1 | Alternativa e consequência |
|---|---|---|
| Unidade protegida | Avaliar a unidade autenticada definida pelo transporte e a entrega ao receptor. Não prometer execução única de uma operação de aplicação entre sessões. | Garantir idempotência de operações entre sessões exigiria identificadores, armazenamento e regras de recuperação próprios. Deve ser especificado e testado separadamente. |
| Contexto | Usar os contextos de chave, direção e sessão definidos pelo protocolo. Registrar como cada contexto evita aceitação de dados de outro contexto e reutilização de nonce. | Um contador global do produto exigiria sincronização e regras próprias de persistência. Não há justificativa aprovada para introduzi-lo em G1. |
| Reordenação e saltos | Seguir a janela ou mecanismo nativo do protocolo, com limites documentados antes do ensaio. Aceitar unidades inéditas dentro do intervalo permitido quando o protocolo as admitir. | Exigir ordem estrita pode descartar tráfego legítimo fora de ordem e conflitar com o transporte. Um limite adicional de salto exigiria justificar o risco de perda de disponibilidade. |
| Estado e concorrência | Atualizar o estado de aceitação somente após autenticação válida e impedir dupla aceitação sob processamento concorrente. Verificar limites antes de conversões estreitas. | Atualizar a janela antes de autenticar permitiria que entrada inválida consumisse estado. A proposta não recomenda essa opção. |
| Troca de chaves e reconexão | Seguir as regras de atualização e retenção do protocolo. Se houver período de aceitação de chaves antigas, manter a proteção de replay correspondente até expirar. Uma nova sessão precisa de contexto criptográfico válido. | Descartar chaves antigas imediatamente pode perder tráfego em trânsito. Reutilizar contexto com nonce repetido comprometeria a proteção. |
| Negociação e dados antecipados | Autenticar a versão e o perfil acordados conforme o mecanismo do protocolo. Recusar perfis proibidos e manter 0-RTT desativado em G1. | Habilitar dados antecipados exigiria uma política própria de replay e idempotência, inclusive entre conexões. |

Os valores de janela, limites de contador, duração de retenção e versões permitidas ficam em aberto até a escolha do protocolo e a revisão do perfil. Registrar valores, unidades e comportamento de fronteira antes de executar os vetores. Um protocolo pode usar espaços de números distintos e conservar numeração ao atualizar chaves. O teste deve respeitar essas regras.

## Resultados condicionais para os vetores P418

| Entrada | Observação proposta após aprovação |
|---|---|
| Cópia de unidade autenticada já aceita | Nenhuma segunda entrega da mesma unidade protegida. Registrar em qual camada a duplicata é descartada. |
| Unidade inédita fora de ordem | Entrega se ainda for válida pelo mecanismo nativo e pelas regras de entrega do transporte. Fora do intervalo permitido, nenhuma entrega. |
| Salto autenticado grande | Observar avanço ou recusa conforme os limites declarados do protocolo. Verificar que a decisão não reabre unidades já aceitas. |
| Valores próximos de 2^32 e do máximo do contador | Verificar os limites do perfil em cada alvo suportado. Sem truncamento, wrap ou reutilização de nonce sob a mesma chave. Valores fora do domínio são recusados. |
| Contador alto com autenticação inválida | Nenhuma entrega e nenhum avanço do estado de replay. Uma unidade válida de controle continua aceitável. |
| Duas cópias concorrentes | No máximo uma aceitação da unidade protegida, inclusive quando ambas chegam antes de concluir a autenticação. |
| Chave anterior durante e após retenção | Durante a retenção, aplicar a política do protocolo e preservar a deduplicação. Após expirar, dados dessa chave não são entregues. |
| Reconexão com cópia da sessão anterior | Nenhuma entrega da cópia no novo contexto. Dados novos válidos podem ser aceitos conforme o protocolo. |
| Perfil proibido ou negociação adulterada | Não estabelecer sessão utilizável com o perfil proibido nem entregar payload antes da validação da negociação. |
| Dados antecipados | Com 0-RTT desativado, não entregar payload antecipado. Uma eventual habilitação futura exige revisão própria. |
| Mesma operação enviada em duas sessões válidas | Registrar que a proteção de transporte, por si só, não garante execução única. A idempotência de aplicação permanece fora deste ensaio. |

Retransmitir dados legítimos em uma nova unidade do transporte pode ser necessário para entrega confiável. O ensaio deve distinguir retransmissão de transporte, entrega ao aplicativo e repetição de operação. Se a interface não permitir observar uma etapa, registrar a lacuna e a evidência necessária.

## Encaminhamento

O titular pode aceitar, ajustar ou rejeitar cada linha da primeira tabela. Após decisão explícita, atualizar a rastreabilidade P207/P419 e definir os valores do perfil antes de congelar os resultados de aceite. A seleção A00 e a aceitação da bancada P35 continuam pendentes.

Referências técnicas de comparação, sem seleção de QUIC ou TLS para o produto

- [RFC 9000, seção 12.3](https://www.rfc-editor.org/rfc/rfc9000.html#section-12.3), espaços de números de pacote.
- [RFC 9001, seção 9.2](https://www.rfc-editor.org/rfc/rfc9001.html#section-9.2), considerações de replay para 0-RTT.
- [RFC 9368, seção 4](https://www.rfc-editor.org/rfc/rfc9368.html#section-4), prevenção de downgrade de versão.
- [P207](A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md), [P418](A00-P418-G1-FIXTURE-TRUST-AND-REPLAY-VECTORS-DRAFT-2026-12-15.md) e [P419](A00-P419-G1-D1-D8-OWNER-REVIEW-PACKET-2026-12-15.md).
