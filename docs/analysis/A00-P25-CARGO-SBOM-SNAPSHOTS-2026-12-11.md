# A00 P25 — SBOMs estáticos dos comparadores primários

Data: 11/12/2026

Estado: parcial. Foram produzidos três snapshots CycloneDX 1.6 para perfis de dependência Linux fixados. Eles ampliam o inventário P4–P9, mas não fecham o SBOM completo pedido pelo gate A00. Nenhum candidato foi selecionado ou integrado.

## Fontes e perfis

| Candidato / papel | Commit auditado | Perfil e alvo | Pacotes (inclui raiz) | Arestas normal/build | Checksums SHA-256 do Cargo.lock | SHA-256 do Cargo.lock |
|---|---|---|---:|---:|---:|---|
| FIPS / rede | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | defaults; `x86_64-unknown-linux-gnu` | 304 | 700 | 303/304 | `aec140884fa4c7cd956dd91af13903e2442c4855d1d510c1ca5a995d0efc48f2` |
| Freenet / serviços | `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` | defaults; `x86_64-unknown-linux-gnu` | 406 | 1.172 | 405/406 | `1c5d4e44ad640fc1964bc5cd96d536c31aaaab3e90a7b051c4388b1e589cf2e0` |
| rust-libp2p / baseline de transporte | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | sem defaults, `noise,quic`; `x86_64-unknown-linux-gnu` | 205 | 494 | 194/205 | `e7b2d559a241f6e11e6b7ae48b215f825a8b74f465ca39e1709041ada0034099` |

Os checksums dos snapshots P25 foram copiados do campo `checksum` do lockfile fixado quando presente; não representam verificação dos archives para aqueles perfis históricos. P219 verificou separadamente os archives dos três perfis nativos P217/P218. Raízes e pacotes locais sem checksum mantêm essa ausência. O SHA-256 do lockfile identifica o arquivo usado no perfil.

**Qualificação do host:** os comandos P25 foram executados no checkout Windows. `--target x86_64-unknown-linux-gnu` seleciona dependências do produto para Linux, mas as dependências condicionadas e `build` continuam refletindo o host Windows. Portanto, esses snapshots representam uma compilação cruzada Windows→Linux, e seus totais não devem ser chamados de grafo Linux nativo. P217/P218 emitem perfis nativos Linux separadamente.

## Artefatos

- [FIPS — Linux defaults](sbom/A00-P25-FIPS-LINUX-DEFAULT.cdx.json)
- [Freenet — Linux defaults](sbom/A00-P25-FREENET-LINUX-DEFAULT.cdx.json)
- [rust-libp2p — Linux sem defaults, Noise + QUIC](sbom/A00-P25-RUST-LIBP2P-LINUX-NO-DEFAULT-NOISE-QUIC.cdx.json)

Cada BOM registra o commit upstream, o perfil, o alvo, o hash do lockfile, a origem da aresta e as dependências Cargo. A declaração `license` de Cargo foi preservada literalmente como nome de licença CycloneDX e propriedade `cargo:license-declaration`; não foi reinterpretada como expressão SPDX. Um `license_file` declarado é registrado pelo nome do arquivo. Esses campos vêm dos manifests e não comprovam conteúdo, inclusão na distribuição nem compatibilidade jurídica. P4–P9 permanecem as evidências complementares de licenças/arquivos.

## Método e reprodução

Os clones de leitura estavam limpos e nos commits acima. Resolução de metadados e árvores usou Cargo offline e lockado; não houve `build`, teste, benchmark ou execução de binários dos candidatos. `cargo metadata` sem filtro de plataforma foi usado somente como catálogo de manifests/licenças; seu grafo de resolução não foi usado, pois a unificação de features de workspace pode ampliar o perfil. As arestas vieram de `cargo tree` invocado no pacote e alvo específicos.

Com `<clone>` apontando para o clone fixado de cada candidato, a coleta foi:

```sh
cargo metadata --offline --locked --manifest-path <manifest-do-pacote> --format-version 1
cargo tree --offline --locked --manifest-path <manifest-do-pacote> --package <pacote@versão> --target x86_64-unknown-linux-gnu --edges normal,build --prefix depth --format "{p}"
```

Para FIPS, `<manifest-do-pacote>` é `Cargo.toml` na raiz do clone e o pacote é `fips-mesh@0.5.3`; a referência anterior a `fips/Cargo.toml` estava incorreta. Para Freenet, use `freenet-core/crates/core/Cargo.toml` e `freenet@0.2.176`. Para rust-libp2p, use `rust-libp2p/libp2p/Cargo.toml`, `libp2p@0.57.1`, acrescentando `--no-default-features --features noise,quic` ao comando `cargo tree`. O alvo foi sempre Linux x86-64. A seleção exclui dependências `dev` e inclui arestas `normal` e `build`.

O catálogo Cargo foi associado às linhas de profundidade do `cargo tree` por nome/versão; todos os 304/406/205 pacotes tiveram mapeamento único. As arestas repetidas foram deduplicadas, refs foram verificadas contra os componentes e não restaram refs pendentes. Isto é uma checagem estrutural dos JSONs; o schema CycloneDX não foi validado com ferramenta independente.

Os snapshots foram emitidos por uma conversão temporária com biblioteca padrão, não incluída no repositório. Assim, commits, lockfiles e comandos fixam a coleta, mas a geração byte a byte ainda não é reproduzível a partir do repositório sozinho; o timestamp também identifica esta geração. O gate exige um gerador auditável/nativo e uma reprodução independente antes de considerar esta saída concluída. Não foi adicionada dependência ou ferramenta Python ao projeto.

## Limites e continuação

Este recorte cobre apenas os três comparadores primários e um perfil Linux de cada um. Não cobre todos os candidatos, targets, features, artefatos publicados, licenças/avisos completos, nem builds, testes negativos, interoperabilidade ou hardware. A varredura não substitui avaliação de `unsafe`/FFI nem revisão humana. Matriz continua N/D; não há parecer de licença, nota, adoção ou mudança arquitetural. A00 permanece PENDENTE.

P217/P218 fecham a geração nativa e reproduzível dos três perfis primários em host/alvo Linux, sem substituir os snapshots históricos P25. Próximo trabalho: expandir o inventário aos candidatos, targets e features definidos no gate; concluir notices e revisão jurídica, builds, testes negativos, interoperabilidade e benchmarks, ainda sem aprovar adoção.

## Atualização P216 — Freenet v0.2.177 e hash do lockfile

P216 comparou o alvo Linux padrão de `freenet@0.2.177` ao snapshot P25 de `v0.2.176` no mesmo host Windows: os 405 componentes externos, 1.172 arestas, 93 dependências diretas e as declarações Cargo coincidem para esse perfil de compilação cruzada. A raiz, o commit e o hash do lockfile no JSON P25 continuavam antigos. [Relatório P216](A00-P216-FREENET-SBOM-GRAPH-RECHECK-2026-12-13.md).

O SHA-256 `1c5d4e44…` registrado na tabela P25 reproduz ao converter o blob Git LF de `v0.2.176` para CRLF, como no checkout Windows com `core.autocrlf=true` usado nesta rechecagem. O blob LF em si tem SHA-256 `a4b9d4be42d084b4553717096edd6504e079530d6518adc9df471e826f7801f5`. Portanto, o hash de arquivo depende da terminação de linha.

## Atualização P217 — Freenet nativo Linux

P217 adiciona o gerador Rust e emite o CycloneDX atual de `freenet@0.2.177` em host e alvo `x86_64-unknown-linux-gnu`: 403 nós incluindo a raiz, 1.169 arestas e 92 dependências diretas. As contagens são menores que P25/P216 porque o grafo nativo Linux não inclui `winres@0.1.12`, `toml@0.5.11` usado por ele nem `windows-link@0.2.1` condicionado ao host Windows. O JSON CycloneDX 1.6 validou no CLI independente e duas emissões tiveram SHA-256 idêntico. [Relatório P217](A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md).

## Atualização P218 — FIPS e rust-libp2p nativos Linux

P218 emite SBOMs nativos para FIPS `v0.5.3` e rust-libp2p `v0.57.1` com o mesmo gerador. FIPS tem 303 nós, 700 arestas e 40 diretas; rust-libp2p Noise+QUIC sem defaults tem 206 nós, 496 arestas e 14 diretas. P25 permanece como snapshot Windows→Linux; a diferença do host inclui `windows-link` no FIPS e `pkg-config` no libp2p. Os dois documentos validaram no CycloneDX CLI 0.33.1. [Relatório P218](A00-P218-NATIVE-LINUX-SBOMS-FIPS-LIBP2P-2026-12-13.md).

## Atualização P219 — integridade dos archives Cargo

P219 baixou com `cargo fetch --locked` os archives associados aos três perfis nativos e comparou seus SHA-256 com os checksums dos SBOMs. Os 899 registros de dependências de registry coincidem, cobrindo 650 identidades únicas `nome@versão`; os dez componentes de workspace do rust-libp2p não têm archive `.crate`. Isso confirma a identidade byte a byte em relação ao lockfile para esses archives, sem provar identidade do publicador ou fechar licenças/notices. [Relatório](A00-P219-CARGO-ARCHIVE-CHECKSUM-VERIFICATION-2026-12-13.md) · [CSV](sbom/A00-P219-REGISTRY-ARCHIVE-CHECKSUMS-2026-12-13.csv).

## Atualização P220 — arquivos de licença e notice

P220 inventaria caminhos convencionais nos 650 archives únicos: 858 das 899 associações por perfil têm caminho de licença/notice, e 41 não. Seis dos casos sem caminho declaram GPL/LGPL/WTFPL nos perfis FIPS/Freenet. `cargo package --list` encontra `LICENSE` no pacote FIPS e `LICENSE.md` no Freenet `v0.2.177`; a lista do `libp2p` `v0.57.1` e de seus dez crates workspace não inclui arquivo convencional, embora a raiz do checkout contenha `LICENSE`. O CSV preserva os resultados por componente. É triagem de caminhos, não leitura do conteúdo nem parecer de licença. [Relatório](A00-P220-CRATE-LICENSE-NOTICE-PATH-INVENTORY-2026-12-13.md) · [CSV](sbom/A00-P220-CRATE-LICENSE-ASSET-PATHS-2026-12-13.csv).

## Atualização P221 — fontes e conteúdo dos seis archives sinalizados

P221 fixa pelos metadados de VCS e consulta os commits de source de `rustables`, `rustables-macros`, `tun`, `freenet-crypto`, `freenet-macros` e `pav_regression`. Os arquivos GPL/MIT/Apache do source Rustables e LGPL do source Freenet não aparecem nos archives observados; `rustables` ainda tem header no código publicado que aponta ao `LICENSE` ausente. Tun traz manifest e badge WTFPL sem texto integral localizado. Pav traz frase LGPL versão 3 no README, contra declaração Cargo `LGPL-3.0-or-later`, diferença a reconciliar. P221 não valida a relação jurídica de conteúdo nem prova que o SHA de source declarou a publicação; os seis checksums de archive coincidem com P219. [Relatório](A00-P221-CRATE-LICENSE-SOURCE-RECONCILIATION-2026-12-13.md) · [CSV](sbom/A00-P221-CRATE-LICENSE-SOURCE-RECONCILIATION-2026-12-13.csv).

## Atualização P222 — outros 35 archives sem caminho legal

P222 compara os 35 archives restantes com P220/P219: os hashes e os campos `license` dos manifests coincidem nos 35. Dezesseis têm indicação textual fora do manifest (SPDX, README ou header); 19 não tiveram marcador no README e nas primeiras 50 linhas de `src/lib.rs` consultadas. Os READMEs de `const-str`, `delegate` e crates Rust Nostr referenciam arquivos ausentes nos archives; os badges OpenTelemetry apontam para caminhos externos não consultados. `bitcoin_hashes` e `bitcoin-io` não trazem `.cargo_vcs_info.json`. Resultado de triagem delimitada, sem conclusão jurídica ou prova de source/publicador. [Relatório](A00-P222-REMAINING-CRATE-LICENSE-TEXT-SCREEN-2026-12-13.md) · [CSV](sbom/A00-P222-REMAINING-35-CRATE-LICENSE-TEXT-SCREEN-2026-12-13.csv).

## Atualização P223 — assets upstream dos archives sinalizados

P223 fixa 15 crates pelos metadados VCS e resolve os dois pins ausentes de bitcoin pelos tags de release; em todos os 17, `Cargo.toml.orig`, README e `src/lib.rs` selecionados conferem byte a byte com blobs do source (51/51). Para bitcoin, todos os demais arquivos de source no archive também correspondem, exceto `Cargo.lock`, sem arquivo equivalente na tag. Dezesseis trees contêm documentos integrais de licença omitidos do archive; `if-watch` não contém documento convencional nem no source fixado. Os links OpenTelemetry para `<crate>/LICENSE` não correspondem a arquivos nesses subdiretórios no commit, embora a raiz do repositório tenha `LICENSE`. [Relatório](A00-P223-SOURCE-LICENSE-ASSET-RECONCILIATION-2026-12-13.md) · [CSV](sbom/A00-P223-SOURCE-LICENSE-ASSET-RECONCILIATION-2026-12-13.csv).

## Atualização P224 — últimos 18 casos manifest-only

P224 consulta os 18 sources fixados pelo `.cargo_vcs_info.json`; os SHA-256 dos archives conferem com P222 em 18/18. Dos 45 `Cargo.toml.orig`, README e `src/lib.rs` comparados, 44 coincidem byte a byte com blobs; `match-lookup/src/lib.rs` coincide após normalização LF/CRLF. Treze trees contêm texto integral: `asn1-rs-impl`, os 11 crates Cranelift/Wasmtime e `match-lookup` (cujo source guarda MIT em um arquivo chamado ` LICENSE`, com espaço inicial). Os cinco sources de `base256emoji`, `base45`, `convert_case`, `custom_debug` e `custom_debug_derive` não exibem nome convencional de licença/notice. Todos os documentos encontrados faltam nos archives. Com isso, os 41 casos P220 sem caminho convencional têm source fixado consultado; revisão de distribuição e conclusão jurídica continuam pendentes. [Relatório](A00-P224-FINAL-MANIFEST-ONLY-SOURCE-RECONCILIATION-2026-12-13.md) · [CSV](sbom/A00-P224-FINAL-MANIFEST-ONLY-SOURCE-RECONCILIATION-2026-12-13.csv).

## Atualização P225 — atlas de dependências upstream

P225 consolida os CycloneDX P217/P218 em [nós](sbom/A00-P225-UPSTREAM-DEPENDENCY-NODES-2026-12-13.csv), [arestas](sbom/A00-P225-UPSTREAM-DEPENDENCY-EDGES-2026-12-13.csv), [repositórios](sbom/A00-P225-UPSTREAM-REPOSITORIES-2026-12-13.csv) e [resumo JSON](sbom/A00-P225-UPSTREAM-DEPENDENCY-SUMMARY-2026-12-13.json). São 909 associações componente/perfil, 660 componentes purl únicos, dez crates workspace, três raízes, 2.365 arestas e 335 raízes upstream. O cruzamento com P219/P220 não encontrou conflito nem nó sem repositório/pin registrado. Sete archives sem `.cargo_vcs_info.json` têm comparação de tags/histórico e conteúdo documentada em P223/P225; os 643 pins declarados nos demais archives ainda não foram verificados contra source. Três URLs Wasmtime foram inferidas pelo commit compartilhado entre crates irmãs. Esta fotografia CSV/JSON não tem agregador Rust nem visualização SVG, que permanecem pendentes; não é parecer de licença nem decisão de adoção. [Relatório P225](A00-P225-UPSTREAM-DEPENDENCY-ATLAS-2026-12-13.md).

## Atualização P226 — sobreposição entre perfis

P226 cruza os 660 purls únicos do atlas P225: 479 aparecem em um perfil, 113 em exatamente dois e 68 nos três. Por nome de crate, 510 famílias se distribuem em 294/100/116 presentes em um/dois/três perfis, pois a identidade por nome ignora a versão. Os roots compartilham nove purls diretos FIPS↔Freenet, um FIPS↔libp2p e três Freenet↔libp2p; o único purl direto em todos é `futures@0.3.34`. O CSV mostra 216 famílias compartilhadas e as versões por perfil. Diferenças de `tokio`, `rustls`, `sha2` e outros são trilha de revisão, sem conclusão de compatibilidade ou segurança. Nenhuma nota ou adoção muda. [Relatório P226](A00-P226-CROSS-PROFILE-DEPENDENCY-OVERLAP-2026-12-13.md) · [CSV](sbom/A00-P226-CROSS-PROFILE-DEPENDENCY-OVERLAP-2026-12-13.csv).

P227 rastreia 21 combinações pacote/perfil de famílias divergentes por rotas mínimas do atlas P225 e compara relação direta/transitiva com os manifests source fixados. O recorte explica a origem de versões como `curve25519-dalek` e Tokio sem provar ativação de feature, compilação ou uso runtime. [Relatório](A00-P227-VERSION-DIVERGENCE-PATH-ATTRIBUTION-2026-12-13.md) · [CSV](sbom/A00-P227-VERSION-DIVERGENCE-SHORTEST-PATHS-2026-12-13.csv) · [JSON](sbom/A00-P227-VERSION-DIVERGENCE-PATH-SUMMARY-2026-12-13.json).

P228 adiciona um gerador Rust da camada CycloneDX-base: valida referências e recria nós/arestas com 2.365/2.365 arestas coincidentes com P225. Os 353 URLs VCS brutos e as três associações sem URL ficam declarados; a saída não repõe a normalização de raízes nem a reconciliação de source pins/licenças. [Relatório](A00-P228-CYCLONEDX-DEPENDENCY-ATLAS-GENERATOR-2026-12-13.md) · [nós](sbom/A00-P228-CYCLONEDX-DEPENDENCY-NODES-2026-12-13.csv) · [arestas](sbom/A00-P228-CYCLONEDX-DEPENDENCY-EDGES-2026-12-13.csv).

P229 acrescenta três SVGs gerados pelo mesmo utilitário Rust a partir dos CycloneDX de perfis nativos, com 303/700 nós/arestas FIPS, 403/1.169 Freenet e 206/496 libp2p. A camada registra origem e hashes dos SBOMs; permanece representação estática de arestas `normal,build`, sem provar ativação, binário ou runtime. [Relatório e visualizações](A00-P229-DEPENDENCY-GRAPH-SVG-2026-12-13.md).

P230 acrescenta uma reconciliação automatizada por perfil entre os SBOMs, verificações SHA-256 de P219 e caminhos de licença/notice P220. Os 899 hashes de registry coincidem e os 912 registros preservam também workspace e raízes. Pins VCS e repositórios normalizados continuam não reproduzidos. [Relatório, CSV e resumo](A00-P230-CARGO-EVIDENCE-RECONCILIATION-2026-12-13.md).

P231 reabre os 650 archives no cache usado pela verificação P219, recalcula seus hashes e confere os 643 pares commit/path extraídos de `.cargo_vcs_info.json` com o CSV P225; os sete casos sem metadata mantêm a reconciliação por source à parte. Os pins VCS continuam sem verificação dos 643 commits contra árvores upstream. [Relatório e CSV](A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.md).
