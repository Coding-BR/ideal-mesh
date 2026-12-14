# A00 P257 — comparação de http e reqwest com os commits fixados

Data: 13/12/2026. Gate A00 permanece PENDENTE.

## Objetivo e método

Concluir a comparação estática das duas linhas restantes de artifact esperado ausente em P243: http@1.5.0 e reqwest@0.12.28. Seus archives do cache têm checksums SHA-256 iguais aos registrados em P219/P231. Os campos .cargo_vcs_info.json apontam aos commits pinados e registram dirty=true; path_in_vcs é vazio.

Usei cargo package --list --no-verify --offline nos manifests raiz fixados apenas para listar os membros, sem produzir archive, compilar ou executar o código. A lista de paths coincide integralmente com a lista tar em ambos: 35/35 para http e 47/47 para reqwest. Para comparar source, foram excluídos os artifacts classificados por P233 como gerados por Cargo: .cargo_vcs_info.json, Cargo.toml normalizado e Cargo.lock. Cargo.lock está presente nos archives, mas não nos commits pinados. Cargo.toml.orig foi comparado ao Cargo.toml de cada commit. O CSV registra os OIDs por arquivo: [CSV P257](sbom/A00-P257-HTTP-REQWEST-UPSTREAM-SOURCE-COMPARISON-2026-12-13.csv).

## Resultados

| Crate | Commit fixado | SHA-256 do archive | Archive / lista Cargo | Source comparado | Diferenças de source |
|---|---|---|---:|---:|---|
| http@1.5.0 | [e559023f67e3fad6ecc3ee91307be178e0f13626](https://github.com/hyperium/http/tree/e559023f67e3fad6ecc3ee91307be178e0f13626) | 918d3568bebf352712bc2ef3d46a8bcf1a75b373be6539de198e9105cbbf9ce0 | 35 / 35 | 30/32 blobs iguais | Cargo.toml.orig; CHANGELOG.md |
| reqwest@0.12.28 | [ef2768a823b28bf00e23e218e034be035b08d770](https://github.com/seanmonstar/reqwest/tree/ef2768a823b28bf00e23e218e034be035b08d770) | eddd3ca559203180a307f12d114c268abf583f59b03cb906fd0b3ff8646c1147 | 47 / 47 | 43/44 blobs iguais | Cargo.toml.orig |

Nos dois casos, Cargo.toml.orig difere do manifest pinado somente pela versão: http muda de 1.4.2 para 1.5.0 e reqwest de 0.12.27 para 0.12.28. O archive de http também acrescenta seis linhas de changelog da release 1.5.0. Os outros 30 membros de source de http e os outros 43 de reqwest coincidem por OID. Cargo.lock é distinto da comparação de source e não existe nos commits pinados.

## Efeito sobre P243

P257 completa as comparações estáticas de conteúdo das duas linhas restantes. Com P255 e P256, todos os cinco casos P243 agora têm archive, membership e arquivos de source comparados pelo caminho ou manifest correto. Isso explica os nomes de artifacts esperados pelo P233 sem alterar seus CSVs ou hashes originais. Não há equivalência integral do archive ao commit pinado: os manifests têm bump de versão, http inclui o changelog da release, e os archives contêm Cargo.lock.

A metadata dirty=true e as diferenças de manifest/changelog são evidência sobre o estado do archive, não prova independente do processo de publicação ou da identidade do publicador. Nenhuma dependência, nota, seleção, arquitetura ou snapshot mudou. Nenhum build, teste, script ou código de candidato foi executado.
