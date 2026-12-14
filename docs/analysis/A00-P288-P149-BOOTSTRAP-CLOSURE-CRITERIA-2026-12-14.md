# A00 P288 — critérios verificáveis para fechar P149

Data: 14/12/2026. **P149 aberto; Gate A00 PENDENTE.**

## Objetivo, escopo, risco, interfaces e aceite

**Objetivo:** converter as lacunas de P149 e das rechecagens P283–P287 em critérios observáveis para uma futura decisão de fechamento do bootstrap Freenet.

**Escopo:** cadeia do manifesto e dos binários em `install.sh` e `install.ps1`; política de assinatura do updater; publicação de artefatos; compatibilidade com versões anteriores e recuperação; cópia no mirror e endpoint ao vivo. O quadro consolida evidências dos relatórios P149, P283–P287. Não reexecuta código upstream nem confirma estado posterior às consultas registradas nesses relatórios.

**Risco:** um instalador é a primeira fronteira de confiança. Hashes de arquivos obtidos do mesmo canal que o manifesto detectam inconsistências, mas não autenticam quem publicou o manifesto. Authenticode nos executáveis Windows é uma verificação independente útil e fail-closed no fluxo examinado; não equivale à verificação do `.sigset` híbrido exigido pelo updater.

**Interfaces afetadas:** bootstrap Unix e Windows, manifesto `SHA256SUMS.txt`, `.sig`, `.sshsig`, `.sigset`, trust sets, artefatos de release e scripts distribuídos pelo site. Não altera interfaces ou arquitetura do Ideal Mesh.

**Aceite deste relatório:** cada condição de fechamento deve ter resultado reproduzível, evidência identificável por commit/release/plataforma e revisão humana. Este documento define critérios; não afirma que eles foram implementados ou satisfeitos.

## Estados usados

- **Não atendido:** a evidência observada contradiz o critério.
- **Parcial:** há um controle ou evidência útil, mas falta parte do critério.
- **Pendente:** a evidência disponível não permite concluir ou falta decisão/revisão.
- **Atendido:** evidência direta e revisada demonstra todo o critério no escopo declarado. Nenhum critério recebe este estado nesta rodada.

## Matriz de fechamento

| ID | Critério verificável | Estado em 14/12/2026 | Evidência que falta para fechar |
|---|---|---|---|
| P149-C1 | A política do bootstrap por plataforma identifica os signatários, chaves, algoritmos mínimos e relação com a política do updater. Qualquer exceção legada tem justificativa, responsável, versão de corte e prazo explícitos. | **Parcial** — updater exige `.sigset` Ed25519 + ML-DSA-87; os instaladores observados usam outras verificações ou não consomem o `.sigset`. | Decisão revisada de política para shell e PowerShell, incluindo tratamento de versões antigas e das exceções. |
| P149-C2 | Unix só prossegue para instalar, substituir binários ou iniciar serviço depois que autentica o manifesto por um verificador e signer aceitos. Ausência de assinatura, asset ou verificador termina com erro; checksum do mesmo canal não serve como fallback de autenticidade. | **Não atendido** — o `core/main` pode avisar e retornar sucesso sem `.sshsig` ou verificador; o endpoint Unix ainda serve o script antigo sem SSHSIG. | Mudança de comportamento no source e no instalador servido; casos negativos executados comprovando falha sem autenticação e ausência de efeitos de instalação. |
| P149-C3 | Windows autentica o manifesto segundo a política aprovada antes de alterar a instalação. Authenticode válido, timestamp e publicador esperado nos executáveis são registrados como controle adicional, sem serem classificados como validação do `.sigset`. | **Parcial** — P285/P287 confirmam Authenticode fail-closed nos executáveis e correspondência do script servido; o `.sig` do manifesto é opcional quando falta OpenSSL 3+ e `.sigset` não é consumido. | Política aprovada e execução dos caminhos positivos/negativos em cada versão de PowerShell/Windows suportada; se exigido pela política, validação do `.sigset` pelo bootstrap. |
| P149-C4 | Testes atravessam o fluxo real de instalação e cobrem sucesso válido; manifesto/assinatura ausente, malformada ou inválida; signer/chave errados; bytes ou assets adulterados/ausentes; algoritmo não suportado; verificador indisponível; e garantia de que falha não instala, substitui ou inicia binário. | **Não atendido** — testes Unix documentam sucesso sem verificador como comportamento esperado; não foram executados nas revisões. Não há execução independente do instalador Windows registrada. | Suíte executada em todos os ambientes suportados, com logs vinculados ao commit e demonstração das condições sem efeitos de instalação. |
| P149-C5 | O workflow publica todos os arquivos exigidos pela política, falha quando faltar qualquer um, valida os bytes finais baixados do draft publicado e testa leitura por versões suportadas do verificador. Caminhos pulados não podem produzir release verde sem autenticação equivalente. | **Parcial** — `core/main` configura geração/exigência de `.sshsig`; v0.2.177 publicou `.sig` e `.sigset`, mas não `.sshsig`. O workflow de release híbrido v0.2.177 teve validação pública do `.sigset`. | Uma release real com a combinação aprovada de assinaturas, readback dos assets finais e canário executado nas versões suportadas, sem passo obrigatório pulado. |
| P149-C6 | O comportamento de downgrade é explícito: versões antigas sem o formato novo têm cutoff controlado, atualização não regride a uma versão insegura e há caminho de recuperação compatível com a política de chaves. | **Pendente** — os relatórios identificam a lacuna de compatibilidade; P284 não encontrou limiar operacional definido para elevar `PQ_SIGNING_FIRST_VERSION` nem evidência pública de ensaio/custódia do signer de recovery. | Tabela de suporte/cutoff, testes de upgrade/downgrade, plano e ensaio de recovery, com proveniência revisável do signer. |
| P149-C7 | Os arquivos de origem aprovados, mirror e cada endpoint publicado têm conteúdo comparável por hash/blob; deploy confirma a versão autorizada após publicação e deixa registro vinculável ao commit. | **Não atendido para Unix; parcial para Windows** — endpoint Unix e mirror coincidem com o script da release antiga, não com `core/main`; o endpoint PowerShell coincide com core/mirror no blob observado, mas esse script ainda não valida `.sigset`. | Atualizar e verificar o endpoint Unix; repetir verificações depois do deploy da mudança aprovada; incluir verificação pós-deploy recorrente ou bloqueante. |
| P149-C8 | Uma revisão humana independente examina a política, alterações nos instaladores, workflow, testes, compatibilidade e relatório de deploy antes de declarar P149 fechado. | **Pendente** — as revisões P149–P287 são análises de evidência, não aprovação final da implementação de fechamento. | Parecer independente vinculado ao commit e às evidências acima; resolver observações antes de fechar. |

## Regra de fechamento

P149 só pode mudar para **FECHADO** quando P149-C1–C8 estiverem atendidos. Uma exceção de compatibilidade pode delimitar plataforma, versão e prazo, mas não pode autorizar instalação sem autenticação verificável do manifesto ou do executável. Para C2–C5 e C7, leitura estática ou workflow configurado não substitui execução: apresentar logs de teste e release e conferir o conteúdo servido. Se o bootstrap seguir uma política diferente do updater, a diferença deve ser explícita e aceita na revisão, sem chamar hash, SSHSIG, Authenticode ou `.sigset` de controles equivalentes.

## Resultado desta rodada

O quadro torna a próxima revisão acionável, mas não fecha P149. Os bloqueios mais diretos são o caminho Unix permissivo quando falta assinatura/verificador, a diferença entre script Unix servido e `core/main`, a ausência de `.sigset` nos dois bootstraps e a falta de execução de testes de instalação em plataformas suportadas. O caminho Windows tem evidência relevante de Authenticode e paridade do endpoint nesta consulta, mas isso não satisfaz por si só a política híbrida do updater. P284 acrescenta uma pendência de recuperação e custódia que precisa ser resolvida para uma transição segura.

Não alterei nota de candidato, matriz de pontuação, ADR ou snapshot: nenhuma evidência nova de build/teste comparativo ou mudança de arquitetura foi produzida. Gate A00 permanece PENDENTE. Nenhum teste, build ou instalador foi executado nesta rodada.

## Evidências de base

- [P149 — revisão inicial do bootstrap e downgrade de assinatura](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md).
- [P283 — assinatura híbrida e compatibilidade de release](A00-P283-FREENET-HYBRID-SIGSET-SIGNING-AND-COMPATIBILITY-GATE-2026-12-14.md).
- [P284 — recovery offline e rotação](A00-P284-FREENET-MANUAL-RECOVERY-SIGNING-ROTATION-AUDIT-2026-12-14.md).
- [P285 — Authenticode no bootstrap Windows](A00-P285-FREENET-WINDOWS-BOOTSTRAP-AUTHENTICODE-RECHECK-2026-12-14.md).
- [P286 — rollout SSHSIG do bootstrap Unix](A00-P286-FREENET-UNIX-INSTALLER-SSHSIG-ROLLOUT-RECHECK-2026-12-14.md).
- [P287 — comparação do endpoint Windows com source e mirror](A00-P287-FREENET-WINDOWS-INSTALLER-LIVE-MIRROR-RECHECK-2026-12-14.md).
- [SECURITY.md](../../SECURITY.md) e [ADR-0005](../adr/0005-audit-before-core.md).
