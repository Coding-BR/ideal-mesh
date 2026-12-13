# A00 P225 — atlas de dependências upstream

Data: 13/12/2026.

## Objetivo e escopo

Transformar os três SBOMs CycloneDX nativos Linux de P217/P218 em um inventário legível de componentes, arestas e repositórios upstream. Este artefato atende parcialmente ao item “atlas de dependências” de P212. Não altera a arquitetura planejada, não seleciona candidatos e não aprova dependências.

O escopo contém os perfis fixados abaixo, com arestas Cargo `normal,build`. Os snapshots P25 Windows→Linux não entram nesta agregação.

| Perfil | Commit de fonte | Componentes | Arestas | Diretas | SHA-256 do CycloneDX |
|---|---|---:|---:|---:|---|
| Freenet `freenet@0.2.177`, defaults | `725d894a545d5c80abed12f53253413d800f336f` | 402 | 1.169 | 92 | `36a11871226a8a1b446ddf0006036e7410bce81569c670726a23ffc04ce3ff5e` |
| FIPS `fips-mesh@0.5.3`, defaults | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | 302 | 700 | 40 | `302af27605ab56772852d3ed9d7e629b37832d0bc410e70e56fca4449b4fa2fd` |
| rust-libp2p `libp2p@0.57.1`, sem defaults, Noise+QUIC | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | 205 | 496 | 14 | `2003c05f41b3247aafb53463b745de9f62c0c575b96abd0526d0ff187e35ac6b` |

## Artefatos

- [Nós e componentes por perfil](sbom/A00-P225-UPSTREAM-DEPENDENCY-NODES-2026-12-13.csv) — 663 linhas, incluindo três raízes de candidato.
- [Arestas por perfil](sbom/A00-P225-UPSTREAM-DEPENDENCY-EDGES-2026-12-13.csv) — 2.365 linhas dirigidas; o tipo distingue arestas diretas das transitivas.
- [Repositórios upstream](sbom/A00-P225-UPSTREAM-REPOSITORIES-2026-12-13.csv) — 335 raízes de repositório agrupadas e seus pacotes/perfis.
- [Resumo estruturado](sbom/A00-P225-UPSTREAM-DEPENDENCY-SUMMARY-2026-12-13.json) — perfis, commits, hashes, contagens, bases de origem e limites.

## Método e contagens

As identidades e as arestas vieram dos CycloneDX P217/P218. Os registros foram cruzados por purl com os 909 pares componente/perfil do CSV P219 e as 912 linhas P220, que também incluem as três raízes. O cruzamento não encontrou conflito de metadados e não deixou nó sem repositório ou status de pin de fonte. P219 registra que todos os 899 archives de registry conferem com os checksums do lockfile; os outros dez componentes são fontes locais do workspace rust-libp2p.

O atlas consolida 660 purls de componentes (650 identidades de registry e dez crates locais) e três raízes. As 2.365 arestas incluem 146 ligações raiz→dependência direta e 2.219 ligações transitivas, contadas por perfil. Um mesmo purl pode aparecer em mais de um perfil; a contagem de associações por perfil é 909. O campo `incoming_edge_count_across_profiles` conta observações de arestas de entrada ao longo dos perfis, não um número de dependentes únicos.

Há 335 valores `upstream_repository_root`. Em 647 dos 650 nós de registry, a URL veio diretamente de manifest Cargo ou referência VCS CycloneDX. Três repositórios Wasmtime foram inferidos a partir de pacotes irmãos que compartilham o mesmo commit VCS; essa base está explicitada no CSV. Os URLs não provam que o repositório está ativo, é oficial ou corresponde à distribuição examinada.

## Pins e reconciliação de conteúdo

O atlas registra 643 commits VCS presentes em metadata dos archives. Essa informação é fornecida pelo publicador e não foi verificada contra todas as árvores upstream neste incremento. A presença do commit não é assinatura nem atestado independente de publicação.

Os sete pacotes de registry sem `.cargo_vcs_info.json` foram tratados separadamente. P223 já havia reconciliado por tags e conteúdo os dois casos Bitcoin. Nesta rodada, três crates têm tag de release cujo conteúdo empacotado foi comparado aos blobs correspondentes: [bech32 0.11.1](https://github.com/rust-bitcoin/rust-bech32/tree/bech32-0.11.1), [bech32 0.12.0](https://github.com/rust-bitcoin/rust-bech32/tree/bech32-0.12.0) e [hex-conservative 0.2.2](https://github.com/rust-bitcoin/hex-conservative/tree/hex-conservative-0.2.2). Os commits resolvidos são `9f9e4b198bdca79ff42c91952e94627c6c35e88f`, `50a11bf10734434598385b9c19f1d3856fa9ed4f` e `aa446481ebc35979008e20f929bbb1fd2dfec87c`, respectivamente; 79 arquivos de pacote nesses três casos coincidiram com blobs source.

Para [lru-slab 0.1.2](https://github.com/Ralith/lru-slab/commit/bc52d2102cb496fb9074731d3ab590e9b24bed1e), seis arquivos não gerados coincidem com o commit de histórico `bc52d2102cb496fb9074731d3ab590e9b24bed1e`, que declara a versão 0.1.2; não foi localizada tag de release equivalente. Para [symlink 0.1.0](https://gitlab.com/chris-morgan/symlink/-/commits/master), onze arquivos de pacote coincidem com os commits `f9fef0c05d2594bcfa763810046a473403d1cb53` e `06fb69dc5a091e85c53b57b8f9b56c88cdc346b8`. Ambos declaram 0.1.0 e têm conteúdo de pacote idêntico; como árvores de repositório diferem fora do pacote, o commit exato de publicação permanece ambíguo. O CSV conserva essa ambiguidade.

## Limites e continuidade

A comparação de conteúdo dos cinco casos desta rodada limita-se aos arquivos listados nos archives, excluindo arquivos gerados de Cargo; não autentica o publicador, não valida todos os pacotes upstream e não substitui revisão de segurança ou licença. O inventário P220/P223/P224 continua sendo evidência de caminhos e conteúdos localizados, não parecer jurídico. Este atlas também não avalia manutenção, vulnerabilidades, licenças para uma forma concreta de distribuição, adequação técnica ou comportamento em runtime.

Os CSVs e o resumo são uma fotografia estática dos SBOMs e cruzamentos fixados. À data desta análise ainda não havia agregador Rust comprometido que regenerasse a camada CycloneDX; reexecução automática e uma visualização SVG continuavam pendentes. A ferramenta própria do projeto permanece sujeita à regra Rust nativo de ADR-0004. Não houve build ou teste nesta rodada. Nenhum código de candidato foi executado, nenhuma dependência foi escolhida e nenhuma nota foi atribuída. A arquitetura permanece sem alteração, a matriz segue N/D e o Gate A00 continua PENDENTE.

## Continuidade P228 — agregação da camada CycloneDX

P228 adiciona um comando Rust que lê os três CycloneDX e gera uma camada-base reproduzível de nós, arestas, URLs VCS e resumo. Ele coincide com P225 nas 2.365 arestas, 663 purls incluindo as três raízes e associação direta/transitiva. Os URLs literais (353) não são normalizados para as 335 raízes P225 e três associações não têm URL VCS no SBOM. O comando não recompõe os campos de pin e licença cruzados com evidência P219/P220; portanto, os artefatos enriquecidos deste relatório continuam como camada de referência. P229 gera agora visualizações SVG dos grafos-base; o enriquecimento reproduzível permanece pendente. [Relatório e arquivos P228](A00-P228-CYCLONEDX-DEPENDENCY-ATLAS-GENERATOR-2026-12-13.md) · [Continuidade visual P229](A00-P229-DEPENDENCY-GRAPH-SVG-2026-12-13.md).

## Continuidade P230 — cruzamento reproduzível de checksums e inventário legal

P230 adiciona `atlas cargo-evidence`: lê os três CycloneDX, o CSV P219 e o CSV P220, valida a chave perfil+purl e gera uma linha por associação (912 no total) com origem, relação direta/transitiva, hashes e caminhos. Para as 899 linhas registry, o hash P219 lock/archive coincide com o SHA-256 CycloneDX e o hash do archive listado por P220; dez linhas são fontes workspace e três são raízes. O resumo guarda hashes dos insumos e das saídas. Esta camada não deriva os 643 commits declarados nos archives, o package path nem as 335 raízes upstream normalizadas; esses campos do P225 seguem como dados de referência, sem reprodução independente. [Relatório e artefatos P230](A00-P230-CARGO-EVIDENCE-RECONCILIATION-2026-12-13.md).

## Continuidade P231 — conferência local do metadata VCS dos archives

P231 usa os 650 `.crate` do cache, recalcula SHA-256 e compara com os 899 registros P219 por identidade/purl. Nos 643 archives com `.cargo_vcs_info.json`, `git.sha1` e `path_in_vcs` coincidem com o P225. Os sete sem esse arquivo são detectados como ausentes e mantêm os pins documentados por tags/histórico/comparação de conteúdo. Workspace (10) e raízes (3) coincidem com o commit indicado pelo SBOM de origem. O resultado confirma extração e correspondência do metadata local, mas não verifica os 643 commits na árvore upstream nem autentica publicação. Repositórios normalizados e reconciliação de caminhos continuam como dados de referência. [Relatório e CSV P231](A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.md).

## Continuidade P232 — disponibilidade upstream dos commits e caminhos

P232 consulta os 664 candidatos commit/caminho do P225: 661 commits existem nas fontes públicas verificadas e, desses, 320 incluem a árvore do pacote e 341 são pins da raiz. API GitHub cobre 654 confirmações; Git fetch cobre sete pins em Codeberg/GitLab. Três SHAs declarados por archives Cargo não foram recuperáveis via API nem fetch público na data da rodada. Seus archives continuam checksum-matched, mas a equivalência archive↔fonte e a existência histórica desses commits não foram provadas. [Relatório, CSV e resumo P232](A00-P232-UPSTREAM-PIN-AVAILABILITY-2026-12-13.md).
