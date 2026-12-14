# A00 P362 — revisão da reversão de timeout pós-rekey no FIPS `master`

Data: 14/12/2026. Escopo: leitura estática do FIPS `master` no SHA [`b3f89101f18eb8beeb3b25706df83231d5b9df72`](https://github.com/jmcorgan/fips/commit/b3f89101f18eb8beeb3b25706df83231d5b9df72), rebaseado em P360. Não houve execução, build ou teste do candidato.

## Objetivo e aceite

Explicar a mudança de timeout revertida, o cenário de compatibilidade descrito no commit e o comportamento de inatividade que permanece no head. O resultado deve preservar o histórico P290, separar branch móvel de release e não alterar notas ou decisão A00.

## Mudança e motivo declarado

- O patch `30575d7` havia passado a considerar a última atividade de aplicação **ou** o último rekey concluído para expirar uma sessão. A intenção documentada era evitar que uma sessão recém-reestabelecida pelo peer fosse removida logo após o rekey, deixando o outro lado enviando para um identificador de sessão desconhecido. [Patch original](https://github.com/jmcorgan/fips/commit/30575d7).
- O head `b3f8910` reverte essa regra. O sweep volta a comparar o tempo atual somente com `last_activity` de dados de aplicação; o campo separado de instante do rekey e as chamadas que o atualizavam são removidos. [Reversão e justificativa upstream](https://github.com/jmcorgan/fips/commit/b3f89101f18eb8beeb3b25706df83231d5b9df72) · [Timeout atual](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/handlers/timeout.rs) · [Estado de sessão](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/session/mod.rs).
- A justificativa do revert descreve uma malha mista: um nó atualizado manteria a sessão viva porque seus rekeys reiniciariam o prazo, enquanto um peer em versão antiga removeria a sessão após o mesmo período sem dados de aplicação, sem notificar o outro lado. O nó atualizado então poderia continuar enviando por uma sessão que o peer já removeu; o commit relata descarte como sessão desconhecida até outro rekey. Isso é a motivação declarada pelo mantenedor, não uma reprodução independente nesta análise.
- Com a reversão, um rekey sem dados de aplicação não reinicia esse prazo de inatividade. A regressão integrada `idle_rekey.rs` introduzida junto ao comportamento removido também não permanece nesse branch. O diff e a mensagem do commit foram inspecionados; a cobertura restante do crate não foi reavaliada integralmente.

## Avaliação e limites

A reversão restaura a regra de timeout usada pelas versões antigas, reduzindo a divergência específica descrita para peers mistos. A contrapartida é que rekeys não prolongam, por si sós, uma sessão sem tráfego de aplicação: o sweep poderá removê-la pela idade de `last_activity`. O efeito operacional em reconexão, perda ou latência não foi medido, e esta leitura não demonstra que outros cenários de interoperabilidade estejam cobertos.

O achado é do branch móvel `master` no SHA acima. O pin de release permanece FIPS `v0.5.3`, `f4a5b4a8e61e340e6be7551608109a5c399f8353`, conforme P360; não se transfere esta mudança ao release. Também não altera o runtime Ideal Mesh atual, que ainda não integra o FIPS. P290 continua válido para o SHA anterior que examinou e não foi sobrescrito.

## Decisão e pendências

Sem mudança de arquitetura, snapshot, nota, requisito ou seleção. Se `master` for considerado em comparação futura, testar a matriz de versões mistas com sessão ociosa, rekey periódico e retomada de dados, e medir recuperação após expiração; manter separada a validação do pin release. P35 e Gate A00 continuam pendentes.

## Referências locais

- [P360 — rebaseline dos pins e branches](A00-P360-UPSTREAM-REFERENCE-REBASELINE-2026-12-14.md).
- [P290 — rechecagem anterior do branch](A00-P290-FIPS-ARM32-REPLAY-CURRENT-CI-RECHECK-2026-12-14.md).
