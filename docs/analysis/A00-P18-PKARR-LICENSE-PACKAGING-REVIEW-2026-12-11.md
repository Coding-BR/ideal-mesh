# A00 P18 — licença declarada e empacotamento dos crates PKARR

Data: 11/12/2026
Estado: verificação limitada dos dois pacotes Rust publicados; sem nota, adoção ou decisão jurídica. Gate A00 pendente.

## Escopo e versão

Continuação da lacuna de licença apontada em P17. A fonte é Pubky/PKARR release `v9.0.0`, commit `345230027f17b94a322df385d8ce7b3dac294de3`. Foram examinados os manifests do crate Rust `pkarr 9.0.0` e do daemon `pkarr-relay 3.0.0`, além dos dois artefatos publicados no crates.io. Fontes: [release](https://github.com/Pubky/pkarr/releases/tag/v9.0.0), [manifest pkarr](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/Cargo.toml), [manifest pkarr-relay](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/relay/Cargo.toml), [LICENSE do repositório](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/LICENSE) e [PR #330 sobre empacotamento](https://github.com/Pubky/pkarr/pull/330).

## Resultado

| Pacote | Versão no release | `license` no manifest | Arquivo no artefato crates.io | SHA-256 do `.crate` |
|---|---:|---|---|---|
| `pkarr` | 9.0.0 | `MIT` | `pkarr-9.0.0/LICENSE`, arquivo regular de 1.067 bytes | `c5e60e8b1fb1417698295416b1b1b1bd457b425deab835d6871422012ab3a50b` |
| `pkarr-relay` | 3.0.0 | `MIT` | `pkarr-relay-3.0.0/LICENSE`, arquivo regular de 1.067 bytes | `ce38dc23eba4646433ba53d2d4ab906d97b240c607629be8d9e23d463216cc63` |

O conteúdo `LICENSE` extraído de cada artefato tem o mesmo SHA-256 (`089e801fd0cd8e0258a1e1fe226a1046bb2d702a5349a0ef5a0e232b39a29594`) e começa com “The MIT License (MIT)”. Os arquivos foram encontrados nos pacotes baixados diretamente: [pkarr 9.0.0](https://static.crates.io/crates/pkarr/pkarr-9.0.0.crate) e [pkarr-relay 3.0.0](https://static.crates.io/crates/pkarr-relay/pkarr-relay-3.0.0.crate). A inspeção usou listagem e extração do membro de licença, sem compilar ou executar o código.

No commit fixado, ambos os manifests declaram `license = "MIT"`; o workspace contém um `LICENSE` MIT. O histórico do [PR #330](https://github.com/Pubky/pkarr/pull/330) registra a inclusão da licença nos pacotes Rust e a revisão de Cargo que confirmou a conversão dos links do checkout em arquivos regulares nos artefatos. A inspeção independente dos `.crate` exatos do release v9 confirma a presença do texto nos dois pacotes dessa versão.

## Limites

- Isto confere somente a expressão SPDX e o arquivo de licença dos dois `.crate` Rust citados. Não verifica titularidade, headers, avisos embutidos em fontes, documentação, assets ou obrigações jurídicas.
- O grafo transitivo Cargo e as licenças das dependências não foram inventariados nesta rodada; o workspace all-features não foi resolvido com `cargo metadata`.
- O binding JavaScript `@synonymdev/pkarr 9.0.0`, imagens, instaladores, containers e outros formatos não foram examinados.
- Não foi executado `cargo package`, build, teste, benchmark ou binário upstream. Os artefatos foram lidos como arquivos distribuídos; seus hashes foram registrados para reprodução da inspeção.

Esta evidência confirma que os dois pacotes Rust publicados contêm um texto MIT junto à declaração `MIT` dos manifests. Não conclui compatibilidade para o uso pretendido nem substitui a análise do grafo e dos demais arquivos. Nenhuma nota foi atribuída, nenhum candidato foi escolhido, a matriz permanece N/D e o gate A00 continua pendente.
