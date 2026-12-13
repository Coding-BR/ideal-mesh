# A00 P194 — rechecagem de alcance do Rustables no FIPS atual

Data: 12/12/2026 (America/Sao_Paulo; consulta após 00:00 UTC de 13/12).

## Objetivo e escopo

Verificar se o achado P148 sobre `rustables::Batch` ainda aparece no grafo de dependências do branch padrão atual do FIPS. A leitura foi limitada ao head público `master` `f89d36765d0e2acf028aea2e5a82481036c13052`, aos manifests do workspace e ao `Cargo.lock`. Não houve checkout, build, teste, execução de código ou análise do novo caminho Netlink.

## Evidências

| Fronteira | Evidência | Conclusão limitada |
|---|---|---|
| Revisão atual | `master` aponta para `f89d36765d0e2acf028aea2e5a82481036c13052`. O manifest raiz define workspace `0.6.0-dev` e membros `crates/*`. | Este é um branch de desenvolvimento, não o release `v0.5.3` usado como referência nas fichas A00. |
| Grafo travado | A leitura integral do `Cargo.lock` atual não encontrou pacote `rustables`. O manifest raiz também não declara `rustables` em `[workspace.dependencies]`. | O grafo travado observado no head atual não inclui o crate examinado por P148. |
| Dependências do daemon | `crates/fips/Cargo.toml` declara, para Linux, `rtnetlink`, `netlink-packet-netfilter`, `netlink-packet-core` e `netlink-sys`; não declara `rustables`. | A superfície de Netlink do branch atual usa dependências diferentes. Esta checagem não revisa seus contratos nem o código consumidor. |
| Núcleo | `crates/fips-core/Cargo.toml` lista dependências de protocolo e não declara `rustables`. | A ausência de `rustables` no lockfile é consistente com os manifests consultados; não constitui auditoria integral de todos os alvos ou dependências futuras. |

## Resultado e impacto sobre P148

No `master` consultado, o pacote `rustables` e, portanto, o caminho `rustables::Batch` descrito por P112/P148 não aparecem no grafo travado. Isso delimita o alcance do achado: P148 permanece aplicável ao artefato FIPS `v0.5.3`, cujo lockfile fixa `rustables 0.8.8`, mas não deve ser atribuído por dependência direta ao branch `0.6.0-dev` observado.

Essa mudança no grafo não corrige o código upstream do `rustables 0.8.8`/`0.9.0` nem fecha P148 para consumidores dessas versões. Também não demonstra que o novo caminho Netlink do FIPS seja equivalente ou seguro; `rtnetlink` e os demais crates, seus call sites e a implementação do branch exigem revisão própria antes de qualquer avaliação desse desenvolvimento como candidato.

O escopo principal da ficha FIPS permanece `v0.5.3`. Não há atualização de nota ou decisão de adoção, nenhum código foi importado e nenhum ADR ou snapshot foi alterado. Gate A00 continua PENDENTE.

## Limites

- Leitura estática de manifest e lockfile no SHA informado; sem checkout local ou validação de um release `0.6.x`.
- Nenhum build, teste, Miri, análise de `unsafe`, syscall Netlink, benchmark ou teste de interoperabilidade.
- A ausência no lockfile descreve o grafo deste commit, não garante dependências de outros alvos, alterações posteriores ou futuros releases.

## Fontes

- [Manifest raiz e workspace no FIPS `master`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/Cargo.toml)
- [`Cargo.lock` no FIPS `master`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/Cargo.lock)
- [Manifesto do daemon e dependências Linux](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/Cargo.toml)
- [Manifesto do `fips-core`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/Cargo.toml)
- [P148 — qualificação de soundness no FIPS `v0.5.3`](A00-P148-FIPS-RUSTABLES-BATCH-DROP-SOUNDNESS-QUALIFICATION-2026-12-12.md)
- [P158 — revalidação de `rustables 0.9.0`](A00-P158-RUSTABLES-090-BATCH-OWNERSHIP-FOLLOWUP-2026-12-12.md)
