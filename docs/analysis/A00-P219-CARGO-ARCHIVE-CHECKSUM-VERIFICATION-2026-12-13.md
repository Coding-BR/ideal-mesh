# A00 P219 — verificação dos archives Cargo dos perfis nativos

Data: 13/12/2026.

## Objetivo e fontes fixadas

Verificar se os archives `.crate` dos componentes de registry nos três SBOMs nativos Linux P217/P218 têm os mesmos bytes identificados pelos checksums SHA-256 registrados no lockfile e reproduzidos no CycloneDX. Os clones upstream permaneceram limpos nos commits abaixo:

| Perfil | Release/commit | Componentes externos no SBOM | Registry verificado | Workspace |
|---|---|---:|---:|---:|
| Freenet `freenet@0.2.177`, defaults | `725d894a545d5c80abed12f53253413d800f336f` | 402 | 402 | 0 |
| FIPS `fips-mesh@0.5.3`, defaults | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | 302 | 302 | 0 |
| rust-libp2p `libp2p@0.57.1`, sem defaults, Noise+QUIC | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | 205 | 195 | 10 |

No rust-libp2p, os dez componentes `libp2p-*`, `multistream-select` e `rw-stream-sink` vêm do workspace fixado, não de archives do registry. As fontes estão cobertas pelo commit auditado; o SBOM não lhes atribui checksum de `.crate`.

## Método

Com Cargo `1.100.1`, foi usado um `CARGO_HOME` temporário e isolado. `cargo fetch --locked --manifest-path` baixou os archives dos três clones sem compilar ou executar scripts/testes dos candidatos. O workspace completo pode baixar pacotes opcionais, de desenvolvimento e de outros alvos; a comparação abaixo limita-se aos purls listados nos SBOMs selecionados. Todos os três comandos terminaram com sucesso e `--locked` não alterou os lockfiles. Cargo imprimiu avisos de manifests não relacionados ao fetch: uma dependência de workspace sem uso no Freenet; três no rust-libp2p e ausência de herança explícita de lints em três manifests desse workspace.

Para cada componente com `cargo:source` `registry+https://github.com/rust-lang/crates.io-index`, o SHA-256 do arquivo `<nome>-<versão>.crate` no cache foi calculado com `Get-FileHash -Algorithm SHA256` e comparado ao campo SHA-256 do componente no CycloneDX, derivado do checksum do `Cargo.lock`. Os commits, hashes normalizados dos lockfiles e hashes dos SBOMs foram rechecados após o fetch; os clones permaneceram sem alterações.

O CSV [P219 — resultados por componente e perfil](sbom/A00-P219-REGISTRY-ARCHIVE-CHECKSUMS-2026-12-13.csv) contém uma linha por componente externo e perfil (909 linhas de dados). Reproduz o nome do perfil, purl, origem Cargo, checksum esperado, hash observado e resultado.

## Resultado

- 899 linhas de perfil correspondem a dependências de registry; todas as 899 hashes dos archives coincidem com as hashes SHA-256 do SBOM. Não houve archive ausente nem divergência.
- As 899 linhas representam 650 identidades únicas `nome@versão` entre os três perfis.
- As dez linhas restantes são crates locais do workspace rust-libp2p e não têm archive de registry para comparar.
- SHA-256 normalizado LF do CSV de evidência: `8aa0220f564c7fef3389d7dd2ee4a08ee6d4235365368817e546dfd17faa9f66`.

| Perfil | SHA-256 LF de `Cargo.lock` | SHA-256 do CycloneDX |
|---|---|---|
| Freenet | `c0c1f0e19edc09b955a95314d882f2082d4a520639834859bc3b1ab9c26dfd3a` | `36a11871226a8a1b446ddf0006036e7410bce81569c670726a23ffc04ce3ff5e` |
| FIPS | `70b1e2a25c3d626f9b4c006ab46456075f1ffdde0c2fd1a7529752aaf21e5b8a` | `302af27605ab56772852d3ed9d7e629b37832d0bc410e70e56fca4449b4fa2fd` |
| rust-libp2p | `2c76e9db134bcb20c0529f59ec40d03f0d54c2f50bf23678099fb7461c0d33a5` | `2003c05f41b3247aafb53463b745de9f62c0c575b96abd0526d0ff187e35ac6b` |

## Alcance e limites

Isso confirma a identidade byte a byte dos archives verificados em relação aos checksums do lockfile nos três perfis fixados. Não prova identidade do publicador, proveniência independente, segurança do código, integridade de fontes fora dos archives do registry ou que arquivos de licença/notices estejam presentes e corretos. O inventário legal e de distribuição continua pendente. Nenhum build, teste, benchmark ou execução de candidato ocorreu; nenhuma nota, seleção ou dependência mudou. Sem mudança de arquitetura; Gate A00 permanece PENDENTE.
