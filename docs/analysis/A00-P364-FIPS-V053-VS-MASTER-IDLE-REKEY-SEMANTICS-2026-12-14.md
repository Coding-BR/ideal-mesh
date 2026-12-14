# A00 P364 — semântica idle/rekey no FIPS v0.5.3 e master

Data: 14/12/2026. Análise estática de duas revisões fixadas; nenhum código candidato, build ou teste foi executado.

## Objetivo e critérios de aceite

Determinar se a expiração idle do release FIPS v0.5.3 difere da expiração no master analisado em P362/P363, e separar esse sweep do envelhecimento de um rekey pendente.

Aceite:

1. Comparar o predicado de expiração de sessão estabelecida nos dois SHAs.
2. Identificar o papel de timestamps de rekey encontrados no release sem tratá-los como atividade de aplicação.
3. Delimitar o que os testes-fonte cobrem e o que não demonstram.
4. Registrar o resultado sem alterar notas, seleção, snapshot ou arquitetura.

## Escopo, riscos e interfaces

- **Escopo:** somente purge idle, estado de rekey pendente e testes-fonte relacionados nos dois pins abaixo.
- **Fora do escopo:** execução de binários, reprodução de malha mista, comparação integral dos candidatos e avaliação de runtime.
- **Interface observada:** campo de atividade da SessionEntry e predicado interno purge_idle_sessions; nenhuma API pública ou arquivo do Ideal Mesh muda.
- **Risco de leitura:** confundir o timestamp release rekey_completed_ms, que envelhece o slot pending, com atualização de atividade de aplicação poderia atribuir um efeito inexistente ao sweep.
- **Critério de segurança da conclusão:** tratar a igualdade do predicado como resultado estático restrito; não inferir interoperabilidade ou ausência de defeito em runtime.

## Revisões comparadas

| Referência | SHA | Arquivo do sweep |
|---|---|---|
| FIPS release v0.5.3 | f4a5b4a8e61e340e6be7551608109a5c399f8353 | [timeout.rs](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/timeout.rs#L664-L700) |
| FIPS master usado em P360–P363 | b3f89101f18eb8beeb3b25706df83231d5b9df72 | [timeout.rs](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/handlers/timeout.rs#L591-L629) |

O commit do release está identificado como v0.5.3 e altera somente a versão em Cargo.toml e Cargo.lock; seu pai é 2cde3f0. A revisão do branch é o head fixado em P360/P362, não uma referência móvel consultada durante esta comparação. [Commit do release](https://github.com/jmcorgan/fips/commit/f4a5b4a8e61e340e6be7551608109a5c399f8353) · [Commit master](https://github.com/jmcorgan/fips/commit/b3f89101f18eb8beeb3b25706df83231d5b9df72).

## Resultado da comparação

### Expiração de sessão estabelecida

No release, purge_idle_sessions ignora o sweep quando o timeout é zero e remove apenas entradas estabelecidas para as quais now_ms menos last_activity excede o timeout. No master, o teste equivalente compara o tempo monotônico transcorrido desde last_activity com o timeout configurado. Em ambos, a atividade que governa esse purge é last_activity; o instante de conclusão do rekey não aparece no predicado.

Assim, para a regra de expiração idle examinada, v0.5.3 e o master b3f8910 têm a mesma semântica: um rekey sem novos dados de aplicação, por si só, não reinicia esse prazo.

### Timestamp de rekey pendente no release

O release contém rekey_completed_ms. A documentação do campo o associa ao momento em que o handshake FSP de rekey termina e uma sessão nova aparece no slot pending. pending_stale o usa para decidir se esse estado pendente envelheceu; a promoção ou o abandono limpa o timestamp. purge_idle_sessions não o consulta. Portanto, sua presença não muda last_activity nem estende a vida da sessão estabelecida no sweep idle. [Campo e uso](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/session/mod.rs#L820-L837) · [Expiração de pending](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/session/mod.rs#L1118-L1128).

Na revisão master b3f8910, o arquivo [session/mod.rs](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/session/mod.rs) já não contém esse campo; o estado de chaves e cutover é organizado pela máquina de rekey. A constatação está limitada a essa diferença de representação: não é necessário que os dois commits usem o mesmo campo para comparar o predicado idle.

### Cobertura em fonte

- No release, os testes de purge verificam remoção de sessão expirada, retenção de sessão ativa, exclusão de sessão em iniciação, limpeza de pacotes pendentes, timeout desativado e purge quando só há atividade MMP. [Testes de purge](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L3307-L3476).
- Também há testes de rekey em dois nós in-process que cobrem cutover após silêncio e retomada após um estado pending passar do timeout. Eles chamam o fluxo de rekey; não exercitam o sweep purge_idle_sessions durante a sequência. [Cutover após silêncio](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L8342-L8439) · [Retomada após timeout](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L8441-L8527).
- A lista de módulos do release inclui session e rekey_parity, sem módulo idle_rekey dedicado. [Módulos de teste](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/mod.rs#L6-L43).
- A comparação anterior P363 descreve o master: testes idle e rekey separados, sem o cenário combinado removido em P362. O antigo idle_rekey.rs simulava dois nós no mesmo processo, não binários versionados. Isso limita a cobertura observada e não constitui evidência de falha. [P363](A00-P363-FIPS-IDLE-REKEY-TEST-COVERAGE-RECHECK-2026-12-14.md).

## Conclusão e limites

O release v0.5.3 já usa a mesma regra data-only para expirar sessões estabelecidas que aparece no master b3f8910. A reversão registrada em P362 não cria uma diferença dessa regra entre esses dois pins: ela documenta uma mudança temporária de branch e sua reversão. O timestamp rekey_completed_ms do release resolve envelhecimento de estado pending e é independente do purge idle.

No release, os testes-fonte encontrados exercitam o purge idle e transições de rekey em casos distintos. Não localizei, nas fontes dirigidas, o sweep idle sendo combinado com uma sessão que acabou de rekeyar. A cobertura por fonte não valida comportamento em runtime, interoperabilidade de versões, nem o rationale de malha mista. Nenhum teste foi executado nesta análise.

Sem mudança de nota, seleção, snapshot ou arquitetura. Nenhuma interface pública foi alterada. P35 e Gate A00 continuam pendentes.

## Referências locais

- [P363 — cobertura idle/rekey no master](A00-P363-FIPS-IDLE-REKEY-TEST-COVERAGE-RECHECK-2026-12-14.md).
- [P362 — reversão no master](A00-P362-FIPS-MASTER-IDLE-REKEY-REVERSION-REVIEW-2026-12-14.md).
- [P360 — pins de release e branches](A00-P360-UPSTREAM-REFERENCE-REBASELINE-2026-12-14.md).
