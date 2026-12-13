# A00 P226 — sobreposição de dependências entre perfis

Data: 13/12/2026.

## Objetivo e escopo

Quantificar componentes Cargo compartilhados entre os três perfis nativos Linux já fixados em P217/P218 e separar identidade exata (purl = nome+versão) de coincidência apenas pelo nome do crate. A análise usa os nós P225 e mantém os perfis, commits e limites registrados nos SBOMs. É uma evidência comparativa, não uma pontuação, recomendação ou decisão de compatibilidade.

O recorte inclui dependências `normal` e `build`, exclui `dev` e usa somente os alvos/perfis das fontes P217/P218. São 650 purls de crates registry e dez componentes locais do workspace rust-libp2p. A presença no grafo de resolução não prova que um pacote foi compilado, vinculado a um binário ou alcançado em runtime.

## Resultado por par

| Perfis | Mesmo purl (mesmo nome e versão) | Nomes de crate em comum | Nomes em comum sem versão comum | purls diretos compartilhados pelos dois roots |
|---|---:|---:|---:|---:|
| FIPS 0.5.3 ↔ Freenet 0.2.177 | 123 | 187 | 71 | 9 |
| FIPS 0.5.3 ↔ rust-libp2p 0.57.1 | 97 | 125 | 34 | 1 |
| Freenet 0.2.177 ↔ rust-libp2p 0.57.1 | 97 | 136 | 43 | 3 |

Entre os três perfis, 68 identidades purl aparecem em todos; uma delas, `futures@0.3.34`, é dependência direta dos três roots. A distribuição por identidade purl é 479 presentes em um só perfil, 113 em exatamente dois e 68 em todos. Agrupando por nome e ignorando versões, há 510 famílias: 294 em um perfil, 100 em dois e 116 nos três. A distinção importa porque várias famílias usam versões distintas conforme o perfil.

O CSV [P226 — famílias compartilhadas](sbom/A00-P226-CROSS-PROFILE-DEPENDENCY-OVERLAP-2026-12-13.csv) contém as 216 famílias presentes em pelo menos dois perfis: versões por perfil, versões que coincidem, dependência direta por root, purls exatos, repositórios, declarações de licença e estado dos pins. O [resumo JSON](sbom/A00-P226-CROSS-PROFILE-DEPENDENCY-OVERLAP-SUMMARY-2026-12-13.json) preserva as matrizes de sobreposição.

## Exemplos de diferenças de versão

- `tokio`: FIPS e Freenet usam `1.53.1` como dependência direta; o perfil rust-libp2p resolve `1.53.2` transitivamente.
- `rustls`: FIPS e Freenet resolvem `0.23.46`; rust-libp2p resolve `0.23.45`. No grafo observado, é direto no root Freenet e transitivo nos outros dois.
- `clap`: FIPS declara `4.6.6` diretamente e Freenet `4.6.10` diretamente; não aparece no perfil selecionado de rust-libp2p.
- `sha2`: FIPS tem `0.11.0`; Freenet tem `0.10.9` e `0.11.3`; rust-libp2p tem `0.10.9` e `0.11.0`. Os crates de versão 0.11 são diretos nos roots FIPS/Freenet, respectivamente.
- `curve25519-dalek`: Freenet resolve `4.1.3` diretamente e `5.1.0` transitivamente; rust-libp2p resolve `5.0.0` transitivamente. Não aparece no perfil FIPS analisado.

Esses casos apontam perguntas específicas para revisão de chamadas, features, limites de versão e feature-unification; a diferença de versão por si só não demonstra defeito, incompatibilidade ou risco. O grupo de arestas inclui build dependencies, portanto também é preciso separar uso de build do código que chega ao artefato.

## Interpretação e limites

A interseção de purls mostra identidade declarada por nome/versão, não igualdade criptográfica dos sources. P219 confirma os hashes dos archives de registry contra os checksums do lockfile, mas não autentica os publicadores. Não se deve inferir que alta sobreposição torna candidatos intercambiáveis: os três perfis têm funções, features e dependências diretas distintas. A contagem também não avalia licença, manutenção, CVEs, segurança, desempenho ou adequação ao Ideal Mesh.

O CSV/JSON são uma fotografia estática do atlas P225; ainda não há agregador Rust que os regenere automaticamente. Nenhum código de candidato, build, teste, runtime ou benchmark foi executado nesta análise. Nenhuma nota, dependência, ADR, arquitetura ou seleção mudou. Gate A00 permanece PENDENTE.

## Acompanhamento P227 — origem de caminhos

P227 confere manifests e uma rota mínima por purl/perfil para 21 casos, distinguindo dependências diretas da raiz de caminhos transitivos. A leitura esclarece, entre outros exemplos, a dependência Freenet `curve25519-dalek-v4` runtime e o caminho transitivo via `x25519-dalek` para a versão 5.1.0. [Relatório e dados P227](A00-P227-VERSION-DIVERGENCE-PATH-ATTRIBUTION-2026-12-13.md).
