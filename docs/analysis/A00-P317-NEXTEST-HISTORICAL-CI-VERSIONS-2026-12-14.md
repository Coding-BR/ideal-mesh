# A00 P317 — versões históricas do Nextest nos runs de CI

Data: 14/12/2026. **Consulta de logs públicos e metadados de releases; nenhum binário foi instalado e nenhum teste/build foi executado localmente.**

## Objetivo, escopo, risco e aceite

- **Objetivo:** fechar a lacuna P316 sobre qual versão do Nextest os runs dos pins P292 realmente instalaram.
- **Escopo:** logs públicos de jobs para os commits FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353` e Freenet `725d894a545d5c80abed12f53253413d800f336f`; asset Linux x86_64 GNU indicado em cada log; metadados GitHub das releases Nextest.
- **Risco:** uma captura histórica dá reprodutibilidade para aquele run, mas não fixa futuras execuções, porque ambos os workflows instalam `latest`. O run FIPS usou versão anterior a uma correção de segurança em um caminho específico.
- **Aceite:** registrar IDs dos runs/jobs, versões, SHA-256 dos archives e a diferença entre evidência histórica e pin futuro; não alegar execução local nem equivalência automática de CI.

## Evidência consultada

| Pin e run | Ferramenta registrada no log | Archive Linux x86_64 GNU e SHA-256 publicado no asset da release |
|---|---|---|
| FIPS `v0.5.3`; [run 38948773434, job 117136374656](https://github.com/jmcorgan/fips/actions/runs/38948773434/job/117136374656), commit `f4a5b4a...` (16/10/2026) | `cargo-nextest 0.9.143 (60fa45f63 2026-08-04)`; action instalou `latest`; o log registra verificação SHA-256 do download. | `cargo-nextest-0.9.143-x86_64-unknown-linux-gnu.tar.gz` — `66786b9abe23920d022a182d1416b1bbc8130dd4872a9553d76985a1708dcd1e`. [Release e assets](https://github.com/nextest-rs/nextest/releases/tag/cargo-nextest-0.9.143); [digest na API de releases](https://api.github.com/repos/nextest-rs/nextest/releases/tags/cargo-nextest-0.9.143). |
| Freenet `v0.2.177`; [run 48996813199, job 150703881290](https://github.com/freenet/freenet-core/actions/runs/48996813199/job/150703881290), commit `725d894a...` (12/12/2026) | `cargo-nextest 0.9.152 (26ebeda79 2026-11-13)`; action instalou `latest`; o log registra verificação SHA-256 do download. | `cargo-nextest-0.9.152-x86_64-unknown-linux-gnu.tar.gz` — `d039b43c3e0958441b6ad0a39c8884d018b3d2e8fb9928f209074b1100b5e17a`. [Release e assets](https://github.com/nextest-rs/nextest/releases/tag/cargo-nextest-0.9.152); [digest na API de releases](https://api.github.com/repos/nextest-rs/nextest/releases/tags/cargo-nextest-0.9.152). |

Os logs mostram os nomes dos arquivos baixados, a versão reportada pelo executável e a verificação do checksum. Os valores acima são o campo digest SHA-256 dos assets nas respostas da API pública de releases do GitHub; não foram obtidos de uma execução local nem de um download nesta análise.

## Consequência para P35

Guardar esses dois pares versão/hash como **referências dos runs observados**, junto aos IDs de run/job, SHA do candidato e hash da configuração Nextest. Não transformá-los em promessa sobre execuções futuras: os workflows continuam solicitando `latest`, então o resultado pode mudar sem alteração no commit do candidato.

O Nextest 0.9.143 antecede a correção publicada em [0.9.150](https://github.com/nextest-rs/nextest/releases/tag/cargo-nextest-0.9.150) para [GHSA-vc25-qg58-w57c](https://github.com/nextest-rs/nextest/security/advisories/GHSA-vc25-qg58-w57c), ligada à execução de código durante build de portable recordings com `--rerun`. Os comandos P292 consultados usam `cargo nextest run` normal e não usam `--rerun` nem recordings. Se P35 optar por reproduzir exatamente o run FIPS, registrar essa limitação e manter esse caminho desativado; se usar versão corrigida (por exemplo, 0.9.152), declarar que a versão diverge da evidência histórica FIPS. Para Freenet, o run observado já usava 0.9.152.

Assim, o recibo P35 deve separar: (a) versão/hash observados por candidato, (b) versão/hash efetivamente escolhidos e executados no laboratório, e (c) workflow/configuração referenciados. Uma versão comum escolhida para os dois candidatos não equivale a reproduzir o runner histórico FIPS.

## Limites

Esta consulta resolve a versão em **dois jobs históricos**, não fixa o `latest` dos workflows nem prova que todo run de release usou o mesmo asset. Nenhum binário foi baixado/instalado, nenhuma assinatura foi verificada localmente, e nenhuma suite, build ou script do candidato foi executado. P35/cache, host aceito, matriz e Gate A00 permanecem pendentes. Ver também [P316 — revisão dos pins e configs](A00-P316-NEXTEST-TOOL-PIN-REPRODUCIBILITY-2026-12-14.md), [P292 — plano de validação](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) e [P35 — matriz da bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md).
