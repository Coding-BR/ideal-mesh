# A00 P243 — triagem dos cinco artifacts esperados ausentes no P233

Data: 13/12/2026. Estado: os cinco diagnósticos de artifact ausente têm explicações estáticas plausíveis ligadas ao nome/versão/caminho do manifest; nenhum archive foi reproduzido novamente. Gate A00 permanece PENDENTE.

## Objetivo, escopo e aceite

Reexaminar os cinco registros P233 cuja mensagem é `cargo package não gerou <nome-versão esperado>`, usando os SHA-256 dos archives verificados em P219/P231, os manifests `Cargo.toml.orig` dos `.crate` locais e os manifests dos commits upstream fixados. O escopo é esclarecer o que o comparador efetivamente verificou e apontar ambiguidades em nome, versão e caminho do pacote.

Risco principal: interpretar ausência de um arquivo com nome esperado como falha do comando ou diferença de source, embora o Cargo possa ter criado um archive com nome/versão diferente ou o comparador possa ter escolhido outro membro do workspace. O aceite é documentar evidência por crate, preservar os CSVs e hashes P233 e manter qualquer equivalência como não demonstrada até uma comparação corrigida e reproduzida.

## Método e limite

O código P233 executa `cargo package --no-verify --quiet --manifest-path ... --target-dir ...`; se o processo termina com sucesso, procura apenas `target/package/<nome>-<versão>.crate` usando a identidade obtida do SBOM. Quando esse caminho não existe, retorna `cargo package não gerou ...`. Portanto, essa mensagem significa que o arquivo esperado não foi localizado após sucesso do comando; não significa que Cargo retornou erro nem que nenhum archive foi criado.

Foram inspecionados, sem extração executável, os cinco `.crate` já presentes no cache local. Seus SHA-256 coincidem com P219. Os manifests originais e `.cargo_vcs_info.json` foram lidos por `tar -xOf`; os commits e manifests upstream foram consultados em seus caminhos exatos. Nenhum Cargo, build script, teste ou código de candidato foi executado nesta triagem.

## Evidências por caso

| Crate | Source no commit fixado | Manifest original do archive P219 | Interpretação estática |
| --- | --- | --- | --- |
| `http@1.5.0` | O `Cargo.toml` raiz no commit `e559023f67e3fad6ecc3ee91307be178e0f13626` declara `http` versão `1.4.2`. | `Cargo.toml.orig` declara `http` versão `1.5.0`; SHA-256 `918d3568bebf352712bc2ef3d46a8bcf1a75b373be6539de198e9105cbbf9ce0`; VCS aponta ao mesmo commit e marca `dirty=true`. | O artifact produzido a partir do manifest pinado teria identidade de versão diferente da esperada `http-1.5.0.crate`. O estado dirty e a diferença de versão são compatíveis com ajuste no checkout de publicação, mas o artifact alternativo não foi preservado pelo P233 nem confirmado nesta triagem. |
| `reqwest@0.12.28` | O `Cargo.toml` raiz no commit `ef2768a823b28bf00e23e218e034be035b08d770` declara `reqwest` versão `0.12.27`. | `Cargo.toml.orig` declara `reqwest` versão `0.12.28`; SHA-256 `eddd3ca559203180a307f12d114c268abf583f59b03cb906fd0b3ff8646c1147`; VCS aponta ao mesmo commit e marca `dirty=true`. | Como em `http`, a identidade de versão esperada diverge do manifest pinado. Isso explica plausivelmente a ausência do nome esperado e é compatível com ajuste pré-publicação, sem provar qual arquivo alternativo Cargo criou nem o processo do publicador. |
| `rand_chacha@0.3.1` | A raiz do commit `98a0339f99ecfe0467b2829c329bd8b7525a1c21` é o workspace/pacote `rand@0.8.3`; o membro `rand_chacha/Cargo.toml` declara `rand_chacha@0.3.1`. | `Cargo.toml.orig` declara `rand_chacha@0.3.1`; SHA-256 `e6c10a63a0fa32252be49d21e7709d4d4baf8d231c2dbce1eaa8141b9b127d88`; `.cargo_vcs_info.json` não inclui `path_in_vcs`. | O P231 deixou vazio o caminho em subdiretório e o comparador escolhe a raiz do repositório quando `path_in_vcs` está vazio. O membro correto existe, mas a tentativa P233 foi dirigida ao manifest de `rand`, não ao de `rand_chacha`. Comparação do membro ainda não foi reproduzida. |
| `directories-next@2.0.0` | A raiz do commit `1e1aae3136f09ae78495a806d3126a95ea0707dd` declara `dirs-next@2.0.0`. | `Cargo.toml.orig` declara `directories-next@2.0.0`; SHA-256 `339ee130d97a610ea5a5872d2bbb130fdf68884ff09d3028b81bec8a1ac23bbc`; `.cargo_vcs_info.json` aponta ao commit, sem campo `dirty`. | O nome do pacote na raiz fixada difere do nome registrado no archive e esperado pelo comparador. Isso é compatível com um manifest alterado para a publicação, mas ausência do campo `dirty` não prova árvore limpa nem esclarece o processo. O nome diferente pode explicar por que o artifact esperado não foi encontrado. |
| `dirs-sys-next@0.1.2` | No commit `a3b404648ab17c66dfe8321174c0d010d214f4fe`, o membro `dirs-sys/Cargo.toml` declara exatamente `dirs-sys-next@0.1.2`; a raiz é o workspace `dirs-next`. | `Cargo.toml.orig` declara `dirs-sys-next@0.1.2`; SHA-256 `4ebda144c4fe02d1f7ea1a7d9641b6fc6b580adcfa024ae48797ecdeb6825b4d`; `.cargo_vcs_info.json` não inclui `path_in_vcs`. | O caminho de pacote ausente faz o comparador escolher a raiz `dirs-next`, apesar de o pacote estar em `dirs-sys/`. A identidade estática do membro corresponde ao archive; a comparação desse membro ainda não foi reproduzida. |

As referências aos manifests upstream são: [`http/Cargo.toml`](https://github.com/hyperium/http/blob/e559023f67e3fad6ecc3ee91307be178e0f13626/Cargo.toml), [`rand/Cargo.toml`](https://github.com/rust-random/rand/blob/98a0339f99ecfe0467b2829c329bd8b7525a1c21/Cargo.toml), [`rand_chacha/Cargo.toml`](https://github.com/rust-random/rand/blob/98a0339f99ecfe0467b2829c329bd8b7525a1c21/rand_chacha/Cargo.toml), [`reqwest/Cargo.toml`](https://github.com/seanmonstar/reqwest/blob/ef2768a823b28bf00e23e218e034be035b08d770/Cargo.toml), [`dirs/Cargo.toml`](https://github.com/xdg-rs/dirs/blob/1e1aae3136f09ae78495a806d3126a95ea0707dd/Cargo.toml) e [`dirs-sys/Cargo.toml`](https://github.com/xdg-rs/dirs/blob/a3b404648ab17c66dfe8321174c0d010d214f4fe/dirs-sys/Cargo.toml).

## Conclusão

Os cinco casos não devem ser descritos como cinco falhas confirmadas do comando `cargo package`. Pelo próprio fluxo P233, os cinco diagnósticos surgem depois de uma saída de processo bem-sucedida e registram apenas a falta do caminho de artifact esperado. A inspeção aponta duas divergências de versão (`http`, `reqwest`), uma divergência de nome (`directories-next`) e dois caminhos de membro omitidos (`rand_chacha`, `dirs-sys-next`).

P243 não reclassifica os cinco status no CSV P233, não altera os hashes de entrada/saída e não promove crates a equivalentes. Para fechar esses registros, uma etapa futura precisa apontar Cargo ao manifest correto, capturar todos os artifacts criados, comparar sua identidade e então confrontar o conteúdo dos archives com o source pinado. Os outros oito diagnósticos `cargo-package-failed` do P233 (lockfiles alterados, dependências `path` sem versão e dependências yanked) não foram reexaminados aqui. Os três commits indisponíveis de P232 permanecem separados.

Sem mudança de dependência, seleção, snapshot ou arquitetura. Nenhum teste, build, script ou código de candidato foi executado. Gate A00 permanece PENDENTE.

## Artefatos consultados

- P219/P231: SHA-256 e metadata VCS dos cinco archives.
- P233: CSV por candidato, diagnóstico e implementação do verificador em [`source_compare.rs`](../../tools/mesh-architecture/src/dependency_atlas/source_compare.rs), especialmente `package_path` e `package_archive`.
- Cache Cargo local: os cinco archives; todos os SHA-256 conferem com P219.
