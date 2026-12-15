# A00 P467 — triagem OSV dos perfis Linux fixados

[P470](A00-P470-ZSTD-SAFE-FREENET-REACHABILITY-2026-12-15.md) detalha as condições dos 12 avisos de `zstd-safe` no caminho de transporte do Freenet.

[P469](A00-P469-DALEK-AVX512-BACKEND-QUALIFICATION-2026-12-15.md) qualifica as condições de backend de RUSTSEC-2026-0620 por versão.

Consulta em 15/12/2026 aos pacotes crates.io presentes nos SBOMs P217/P218, vinculados aos commits P292. Os [dados da coleta](sbom/A00-P467-OSV-NATIVE-PROFILE-MATCHES-2026-12-15.json) registram hashes dos SBOMs, pares afetados, IDs, datas, aliases, intervalos e caminhos mínimos no grafo.

| Perfil | Pacotes crates.io | Pares com correspondência | IDs retornados por perfil | Grupos por aliases |
| --- | ---: | ---: | ---: | ---: |
| FIPS | 302 | 12 | 14 | 13 |
| Freenet | 402 | 10 | 23 | 23 |
| rust-libp2p | 195 | 9 | 16 | 12 |

Foram consultados 650 pares únicos, com 25 pares correspondentes e 42 IDs únicos na união. A soma por perfil repete pacotes compartilhados. Grupos unem IDs ligados pelos aliases retornados pelo OSV, inclusive ligações transitivas. São grupos de registros, sem equivalência garantida entre todas as consequências. O OSV inclui avisos `unmaintained` e `unsound` da RustSec. A ausência de marca informacional não comprova exploração.

## Evidência e encaminhamento

- **FIPS** — o caminho `fips-mesh → nostr-sdk → nostr-database → lru 0.16.4` chega a [RUSTSEC-2026-0253](https://osv.dev/vulnerability/RUSTSEC-2026-0253). A condição envolve panic no `Drop` de uma chave durante `pop`. Verificar tipos de chave e uso do cache antes de atribuir exposição. O perfil também inclui avisos de manutenção e versões de `serde_json` e `url` com correções publicadas nos registros.
- **Freenet** — `freenet → zstd → zstd-safe 7.2.4` reúne 12 registros RustSec entre 0395 e 0406. O código fixado usa `zstd::stream::raw::Decoder` e buffers inicializados em [wire_compression.rs](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/wire_compression.rs#L309-L340). A declaração `zstd = "0.13"` usa os defaults, que incluem `legacy`. [RUSTSEC-2026-0403](https://osv.dev/vulnerability/RUSTSEC-2026-0403) descreve um caminho pelo writer e declara `read::Decoder`, `decode_all` e bulk fora do caso descrito. O uso raw observado exige revisão específica antes de concluir exposição. [0395](https://osv.dev/vulnerability/RUSTSEC-2026-0395) depende de `StableInBuffer` experimental e [0398](https://osv.dev/vulnerability/RUSTSEC-2026-0398) da API seekable. Não encontramos habilitação explícita dessas features nos manifests do checkout. Há ainda [RUSTSEC-2026-0620](https://osv.dev/vulnerability/RUSTSEC-2026-0620) em `curve25519-dalek 4.1.3`, condicionado ao backend AVX-512.
- **rust-libp2p** — `libp2p → libp2p-noise → snow 0.10.0` chega a [RUSTSEC-2026-0626](https://osv.dev/vulnerability/RUSTSEC-2026-0626), que descreve recuperação incompleta do estado após erro de handshake. [P468](A00-P468-SNOW-LIBP2P-ROLLBACK-TRACE-2026-12-15.md) rastreia a propagação de erros no consumidor. Avaliar a correção 0.10.2. `curve25519-dalek 5.0.0` também corresponde a 0620, sujeito ao backend e à CPU. Quatro pares GHSA/RustSec de `rustls` são aliases; a versão corrigida indicada para a série 0.23 é 0.23.46.
- **Compartilhados** — [0381](https://osv.dev/vulnerability/RUSTSEC-2026-0381) e [0382](https://osv.dev/vulnerability/RUSTSEC-2026-0382) compartilham um CVE. Revisar configuração TLS, alvos e features. As versões fixas indicadas pelo OSV exigem nova resolução e revisão antes de qualquer mudança no pin.

## Método e limites

Foram lidos os componentes com origem `registry+https://github.com/rust-lang/crates.io-index` dos três SBOMs. A consulta [`querybatch`](https://google.github.io/osv.dev/post-v1-querybatch/) usou lotes de até 100 pares, conferindo a quantidade e a ordem das respostas e a ausência de paginação pendente. Os detalhes vieram de `https://api.osv.dev/v1/vulns/{id}`. Datas de modificação foram comparadas na precisão devolvida pelo lote. Os caminhos foram obtidos por busca em largura nas arestas CycloneDX.

Os SBOMs cobrem normal/build nos perfis Linux indicados. Dependências dev, outros alvos, componentes workspace, código efetivamente ligado e configuração de execução exigem verificação própria. A busca textual nos checkouts fixados por mapas com chave `bool` e por features explícitas de zstd não prova ausência de caminhos indiretos. Não houve build, teste ou execução dos candidatos. A00 e P35 seguem pendentes, sem notas ou seleção.
