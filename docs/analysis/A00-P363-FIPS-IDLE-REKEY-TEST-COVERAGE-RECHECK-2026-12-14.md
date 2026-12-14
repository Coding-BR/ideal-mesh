# A00 P363 — cobertura de teste-fonte para idle e rekey no FIPS `master`

Data: 14/12/2026. Escopo: leitura dos testes no SHA FIPS `master` [`b3f89101f18eb8beeb3b25706df83231d5b9df72`](https://github.com/jmcorgan/fips/commit/b3f89101f18eb8beeb3b25706df83231d5b9df72), após a remoção de `idle_rekey.rs` registrada em P362. Nenhum teste foi executado.

## Objetivo e aceite

Determinar se o head ainda tem teste-fonte que combina a expiração de sessão ociosa com o rekey do peer. Distinguir cobertura de timeout e de rekey quando são exercitadas separadamente; não inferir falha a partir de uma lacuna de cobertura.

## Evidência estática

- A lista de módulos `node::tests` no head não declara mais `idle_rekey`. `session.rs` mantém testes unitários do purge: remove sessão expirada; conserva uma sessão com atividade recente; ignora sessão em estado `Initiating`; limpa pacotes TUN pendentes; respeita timeout zero; e não deixa atividade MMP substituir dados de aplicação como atividade. Também há casos para saltos do relógio de parede com relógio monotônico. [Módulos de teste](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/mod.rs) · [Testes de idle](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/session.rs#L3427-L3596) · [Relógio do purge](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/session.rs#L10411-L10448).
- Há outros testes-fonte para rekey: por exemplo, resposta/cutover e liberação de índices; a suíte de sessão também verifica entrega de dados depois do cutover. Esses trechos não chamam o sweep idle na sequência rekeyada. [Resposta ao rekey](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/rekey_answer.rs) · [Sessões](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/session.rs).
- O arquivo removido em P362 combinava os eventos: dois nós de teste, relógio de sessão controlado, um lado com a sessão encerrada/reaberta pelo peer, sweeps em instantes definidos e casos com ou sem pacote de dados. Também exercitava o reinício do prazo nos dois lados. Era uma simulação de sequência no mesmo binário, não execução de versões antigas e atuais como processos separados. [Teste antes da reversão](https://raw.githubusercontent.com/jmcorgan/fips/30575d7/crates/fips/src/node/tests/idle_rekey.rs) · [Remoção no revert](https://github.com/jmcorgan/fips/commit/b3f89101f18eb8beeb3b25706df83231d5b9df72).

## Conclusão e limites

No head consultado, a expiração idle e o handshake de rekey têm cobertura separada, mas a interação entre rekey e sweep que motivou o patch e sua reversão deixou de ter aquele teste integrado. Isso é lacuna de cobertura para a sequência específica, não evidência de que o head falha. A cobertura restante não foi inventariada além dos caminhos citados, e nenhum resultado de teste foi produzido nesta análise.

Se `master` voltar a ser avaliado, uma regressão adequada deve refletir a semântica atual: um rekey sem tráfego de aplicação não atualiza `last_activity`, enquanto a criação/retomada de sessão e o envio posterior de dados têm suas próprias transições. Uma matriz realmente mista requer também testar os binários/SHAs de cada lado; o antigo teste in-process, por si só, não cobre isso. O pin estável continua `v0.5.3` conforme P360; nenhuma conclusão é transferida ao release.

Sem alteração de nota, arquitetura, snapshot ou seleção. P35 e Gate A00 permanecem pendentes.

## Referências locais

- [P362 — reversão do timeout pós-rekey](A00-P362-FIPS-MASTER-IDLE-REKEY-REVERSION-REVIEW-2026-12-14.md).
- [P360 — rebaseline dos pins e branches](A00-P360-UPSTREAM-REFERENCE-REBASELINE-2026-12-14.md).
