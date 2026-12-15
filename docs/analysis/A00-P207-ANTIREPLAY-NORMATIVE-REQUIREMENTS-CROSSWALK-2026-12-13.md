# A00 P207 — especificidade normativa do anti-replay para G1

Data: 13/12/2026.

## Objetivo e escopo

Mapear o requisito anti-replay vigente do Ideal Mesh até os critérios necessários para o protótipo autenticado G1, usando P205/P206 como evidência concreta. Leitura dos documentos normativos e de auditoria locais; sem alterar a especificação, escolher candidato, implementar protocolo ou executar testes.

## Rastreabilidade

| Fonte vigente | Requisito explícito | O que não especifica |
|---|---|---|
| [`SECURITY.md`](../../SECURITY.md) | Proteger conexões contra replay e downgrade. | Contador/nonce, escopo de sessão, janela, rekey, concorrência ou casos de teste. |
| [SPEC v0.7, seção 08](../historico/SPEC-v0.7.txt) | Rejeitar replay, usar protocolos autenticados e negociar versões com proteção contra downgrade. | Definição de replay para mensagens fora de ordem, saltos, reinício e epochs. |
| [SPEC v0.7, roadmap M1](../historico/SPEC-v0.7.txt) | Testar replay em uma LAN com dois PCs e smartphone, junto a identidade e sessão autenticada. | Vetores negativos, requisitos por arquitetura, entrada inválida e critério de aprovação do teste. |
| [SPEC v0.8](../SPEC-v0.8.md) | Mantém as decisões de segurança de v0.7; exige teste negativo de autenticação/isolamento antes de exposição pública. | Casos anti-replay específicos. |
| [SPEC v0.9](../SPEC-v0.9.md) e [ADR-0005](../adr/0005-audit-before-core.md) | Colocam a auditoria A00 e decisão humana antes do núcleo; G1 é protótipo autenticado em laboratório. | Contrato verificável de replay como condição de saída de G1. |
| [P13](A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md) | Classifica o suporte anti-replay/downgrade de Iroh e Veilid como parcial e pede teste negativo. | Não converte esse pedido em semântica do protocolo ou matriz de aceitação. |
| [P205](A00-P205-FIPS-MASTER-REPLAY-WINDOW-32BIT-RECHECK-2026-12-13.md) e [P206](A00-P206-FIPS-MASTER-ARMV7-CI-RESULT-RECHECK-2026-12-13.md) | P205 descreve o narrowing `u64`→`usize` na janela do FIPS; P206 confirma Clippy/cross-compilation ARMv7 no SHA analisado. | O CI não executa a janela, o cenário de replay ou semântica de runtime. O produto Ideal Mesh ainda não tem runtime. |

## Lacuna de especificação

A exigência de rejeitar replay é normativa, mas ainda é ampla demais para pontuar um candidato ou aprovar G1 de modo reprodutível. Em particular, falta definir:

- qual é a unidade protegida (frame de transporte, mensagem de aplicação ou operação idempotente) e a quais chaves, direção, sessão e epoch o identificador se vincula;
- como combinar entrega fora de ordem com deduplicação exatamente uma vez, qual intervalo pode avançar e como tratar saltos grandes e valores no limite do tipo;
- como impedir reutilização/alias de nonce e erros de narrowing em todas as arquiteturas suportadas;
- quando o estado de replay é atualizado em relação à autenticação e como concorrência de decrypt preserva uma única aceitação;
- que retenção/expiração vale durante rekey, reconexão ou retomada, e se há qualquer dado antecipado/0-RTT;
- como a negociação de versão e perfil fica autenticada para impedir downgrade.

P205 mostra por que o limite aritmético não deve ficar implícito: o FIPS `master` examinado mantém um cast de contador de 64 bits antes de validar a janela em `usize`, e o alvo ARMv7 compila no CI sem que o cenário de replay seja executado. Isso **não** demonstra uma vulnerabilidade no Ideal Mesh: não há implementação de rede. Demonstra que “tem janela anti-replay” e “passou cross-compilation” são evidências insuficientes para cumprir o requisito do produto.

## Critérios propostos para aceite de G1

Antes do protótipo sair do laboratório, registrar no contrato do protocolo e verificar, no mínimo:

1. Identificador/counter único por chave, direção e epoch; binding autenticado da sessão e do perfil negociado.
2. Aritmética de largura definida; validar limites antes de narrowing; nunca reutilizar nonce sob a mesma chave. O comportamento de saltos e valores máximos é explícito.
3. Política da janela que rejeita duplicatas e mensagens expiradas, permite apenas reordenação dentro do intervalo declarado e não deixa a mesma mensagem ser aceita duas vezes sob decrypt concorrente.
4. Falha de autenticação não avança o estado anti-replay; transição de rekey e reconexão não reabrem dados protegidos por uma chave/epoch já encerrada.
5. Negociação versionada autenticada contra downgrade. Se houver dados antecipados/0-RTT, sua proteção e idempotência têm casos próprios; caso contrário, declarar esse modo desativado.
6. Testes negativos determinísticos para duplicata, reordenação dentro/fora da janela, salto grande, valores em torno de `2^32`, valor máximo do contador, tag inválida sem consumo de estado, concorrência na mesma sequência, troca de epoch/reconexão e downgrade. Rodar nos alvos suportados, incluindo qualquer alvo 32-bit que o produto declarar.

Esta lista é proposta de gate técnico; não foi incorporada à SPEC e não afirma que um candidato já a atende. A revisão humana deve decidir a política de janela, se “exactly once” se aplica a mensagens ou apenas à proteção criptográfica e quais arquiteturas serão suportadas.

## Conclusão e limites

O requisito de alto nível existe e está vigente por herança da v0.7, mas o critério de aprovação anti-replay para G1 ainda não é verificável. Recomenda-se fechar a semântica e os testes negativos depois da decisão A00 e antes de selecionar/adaptar o protocolo do protótipo. Nenhuma nota da matriz muda; gate A00 e decisão humana continuam pendentes. Não houve build, teste, tráfego, interoperabilidade ou alteração de código upstream.

### Addendum P418 — manter vetores sem resultado até a política ser decidida

P418 separa a convenção de confiança da fixture D3 dos resultados de replay/downgrade D6: um allowlist sintético de teste pode diferenciar peer autorizado de chave válida desconhecida sem definir onboarding do produto; os vetores replay, reordenação, salto/overflow, falha AEAD, concorrência, epoch/drain/restart e downgrade continuam sem resultado esperado até fechar as decisões enumeradas neste relatório. Esta convenção não seleciona janela, counter, algoritmo ou candidato e não altera a conclusão P207. [P418](A00-P418-G1-FIXTURE-TRUST-AND-REPLAY-VECTORS-DRAFT-2026-12-15.md).
