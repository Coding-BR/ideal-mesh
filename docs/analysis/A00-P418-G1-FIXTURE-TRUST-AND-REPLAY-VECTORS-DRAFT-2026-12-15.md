# A00 P418 — confiança da fixture G1 e vetores replay/downgrade

Data: 15/12/2026. Complemento não vinculante a P293/P378/P207. Nenhum protocolo, candidato ou política de produto foi escolhido; nenhum teste foi criado ou executado.

## Objetivo, escopo e aceite

**Objetivo:** tornar D3 útil para uma futura prova negativa de peer autorizado e delimitar o que D6 pode preparar sem inventar semântica anti-replay.

**Escopo:** origem de confiança da fixture G1, separação autenticação/autorização e lista de vetores ainda dependentes de decisão.

**Risco:** chamar uma assinatura válida de “peer autorizado” sem vínculo com uma regra local de confiança; expor chave real em teste público; ou declarar aprovado um replay/downgrade cujo resultado ainda não está especificado.

**Interfaces afetadas:** critérios documentais de G1. Nenhuma identidade de produto, API, algoritmo, janela, contador, dependência, SPEC, ADR, snapshot ou arquitetura muda.

**Aceite:** definir uma convenção de fixture claramente test-only, separar resultados positivos/negativos e registrar quais escolhas P207 são pré-requisitos para vetores com resultado esperado.

## Convenção neutra para D3

Como perfil de teste — não como onboarding do produto — pré-carregar no harness um allowlist explícito de pares `peer_id → chave pública esperada`, com duas identidades sintéticas e chaves privadas descartáveis. O identificador e a chave devem ser comparados ao resultado autenticado do handshake; ter uma chave criptograficamente válida, por si só, não autoriza receber payload. O formato desse allowlist não seleciona algoritmo de identidade nem armazenamento de produção.

| Caso | Preparação | Critério candidato de observação | O que não demonstra |
|---|---|---|---|
| Peer autorizado | Identidade e chave pública aparecem no allowlist da fixture; a outra ponta usa a chave privada sintética correspondente. | Sessão autenticada, identidade/perfil reportados de forma consistente e payload sintético aceito. | Onboarding, pareamento humano, recuperação, rotação/revogação em produção ou proteção de chaves reais. |
| Peer desconhecido | Handshake usa chave válida, mas ausente do allowlist. | Rejeição da autorização antes de aceitar payload de aplicação. Distinguir isso de falha criptográfica do handshake. | Como usuários reais descobrem ou autorizam peers. |
| Identidade/chave incompatíveis | Fixture apresenta identidade declarada diferente da chave vinculada ou material malformado, conforme o protocolo escolhido. | Falha antes de entregar payload; registrar se ocorreu em parsing, autenticação ou autorização. | Que todos os protocolos possíveis codificam identidade do mesmo modo. |
| Mensagem adulterada | Interferir em uma cópia de payload sintético autenticado, sem usar qualquer segredo real. | Nenhum payload alterado é entregue; registrar o motivo observável sem incluir segredo. | Política de replay, que exige sequência separada. |

As chaves privadas sintéticas podem estar conhecidas no source público, portanto não são segredo nem devem ser reutilizadas fora da fixture. O ensaio usa payloads sintéticos e rede isolada. Isso testa a regra allowlist do perfil aprovado, não segurança geral de armazenamento de chaves, nem o fato de uma identidade pública ser pessoa/dispositivo legítimo.

## D6 — resultados dependentes de P207

É possível preparar uma tabela de entradas antes de escolher biblioteca; **não** é possível congelar todos os resultados esperados antes de aprovar a política. P207 identifica que permanecem em aberto a unidade de replay, binding à chave/direção/epoch, reordenação, janela, saltos, limites de largura, atualização após autenticação, concorrência, drain/reconexão e negociação de perfil/downgrade.

| Vetor candidato | Decisão prévia necessária |
|---|---|
| Duplicata idêntica autenticada | Unidade protegida e se duplicata de transporte/operação deve ser rejeitada ou deduplicada. |
| Mensagem válida fora de ordem e mensagem antiga | Janela de reordenação, marco de expiração e diferença entre replay criptográfico e idempotência da aplicação. |
| Salto grande, `2^32` e counter máximo | Largura/limite, rejeição ou avanço de janela e política de overflow em cada arquitetura suportada. |
| Tag inválida com counter alto | Confirmar que estado anti-replay só avança após autenticação bem-sucedida. |
| Duas cópias concorrentes do mesmo counter | Garantir uma única aceitação sob decrypt concorrente e definir o que cada endpoint observa. |
| Counter repetido após rekey/restart | Binding de chave/direção/epoch e estado conservado durante drain ou removido na reconexão. |
| Perfil antigo ou downgrade | Lista de versões/perfis permitidos, binding autenticado da negociação e condição exata de recusa. |

Até as decisões serem feitas, registrar os vetores como candidatos P207, todos sem resultado de aceite. Não copiar automaticamente as dimensões testadas por um candidato para a política Ideal Mesh: elas servem de evidência daquele pin, não de decisão de produto.

## Estado e próximos passos

A recomendação D3 é uma fixture sintética com allowlist explícito de teste; onboarding e confiança do produto permanecem abertos. D6 continua bloqueada pela semântica de P207. Nenhuma nota, peso ou seleção muda; G1/P35/A00 seguem pendentes. Nenhum teste ou build foi executado.

Fontes: [P293 — requisitos e decisões G1](A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md) · [P378 — D1–D8](A00-P378-G1-SCOPE-RECOMMENDATION-DRAFT-2026-12-14.md) · [P207 — lacunas anti-replay](A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md) · [P416 — revisão de D5](A00-P416-G1-D5-FOREGROUND-AND-PEER-SOCKET-SCOPE-2026-12-15.md).
