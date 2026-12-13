# A00 P216 — comparação do grafo SBOM Freenet entre releases

Data: 13/12/2026.

## Objetivo e fontes

Resolver a lacuna registrada em P215: comparar o perfil Cargo que gerou o SBOM P25 com a release oficial `v0.2.177`. O tag atual `v0.2.177` aponta para `725d894a545d5c80abed12f53253413d800f336f`; o tag anterior `v0.2.176` aponta para `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, o mesmo commit fixado em P25. A página oficial ainda marca `v0.2.177` como `Latest` ([release](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)).

Clone temporário limpo em `v0.2.177`; a revisão não alterou esse clone. O perfil foi coletado offline e lockado, sem build, com:

```sh
cargo tree --offline --locked --manifest-path crates/core/Cargo.toml --package freenet@0.2.177 --target x86_64-unknown-linux-gnu --edges normal,build --prefix depth --format '{p}'
cargo metadata --offline --locked --manifest-path crates/core/Cargo.toml --format-version 1
```

**Nota P217 sobre o host:** esses comandos foram executados no Windows, com alvo `x86_64-unknown-linux-gnu`. O alvo seleciona dependências do produto para Linux, mas dependências `build` continuam destinadas ao host Windows. Portanto, os números abaixo são do perfil de compilação cruzada Windows→Linux, não de um build Linux nativo. A comparação entre P25 e P216 continua válida para aquele host/alvo; a descrição anterior como perfil Linux sem qualificação estava incompleta. P217 emitiu separadamente o grafo nativo Linux.

O resultado bruto de `cargo tree` tinha 1.188 linhas. A comparação em PowerShell normalizou o nome/versão do nó raiz para alinhar as releases e deduplicou as arestas, como no JSON P25. O parser usado nessa checagem foi temporário e não foi adicionado ao repositório.

## Resultado da comparação

| Perfil `freenet`, host Windows → alvo Linux x86-64, defaults | P25 `v0.2.176` | `v0.2.177` | Diferença no perfil |
|---|---:|---:|---:|
| Nós incluindo raiz | 406 | 406 | 0 |
| Dependências externas | 405 | 405 | 0 |
| Arestas `normal,build` deduplicadas | 1.172 | 1.172 | 0 |
| Dependências diretas da raiz | 93 | 93 | 0 |

Os 405 nós externos `name@version` coincidem, assim como as 1.172 arestas e as 93 dependências diretas neste host Windows e alvo Linux. Não houve referência sem correspondência nem falha de parsing. A raiz, naturalmente, mudou de `freenet@0.2.176` para `freenet@0.2.177`. As declarações literais `license` do Cargo dos 405 componentes coincidem com o JSON P25; isso só verifica metadados declarados, não textos legais, distribuição de notices ou compatibilidade jurídica. O `license-file` da raiz atual continua declarado como `LICENSE.md`.

O diff entre os `Cargo.lock` dos dois tags contém somente as mudanças de versão dos membros de workspace `fdev` (`0.3.338` → `0.3.339`) e `freenet` (`0.2.176` → `0.2.177`). `fdev` não está no grafo do pacote `freenet` selecionado. Portanto, o hash global do lockfile mudou embora o grafo de dependências externas desse perfil permaneça idêntico.

O checkout Windows usa `core.autocrlf=true`. Reproduzi o hash P25 `1c5d4e44…` sobre o `Cargo.lock` `v0.2.176` com finais CRLF; o `Cargo.lock` de `v0.2.177` no mesmo formato tem SHA-256 `dbcc2f6163e0704d5afb5ff610fa87179cd49a6d39c9a4e7499bc6bd50220102`. Os blobs Git em LF têm hashes diferentes: `a4b9d4be42d084b4553717096edd6504e079530d6518adc9df471e826f7801f5` para `v0.2.176` e `c0c1f0e19edc09b955a95314d882f2082d4a520639834859bc3b1ab9c26dfd3a` para `v0.2.177`. Logo, o hash de lockfile registrado em P25 identifica bytes do checkout Windows com CRLF, não uma representação independente de plataforma; o relatório P25 deve explicitar essa convenção.

## Correção e limites

P215 identificou corretamente que a raiz do SBOM dizia `v0.2.176`. P216 mostrou que o grafo e os totais também descrevem a release `v0.2.177` para o mesmo host Windows e alvo Linux; isso não prova igualdade com o perfil nativo Linux. O arquivo CycloneDX P25 não é um SBOM exato da release atual: sua raiz, commit e hash de lockfile permanecem antigos.

Na rodada P216, não foi gerado outro CycloneDX nem validado o JSON por ferramenta de schema independente; a comparação foi ad hoc. P217 fechou essas duas lacunas para um perfil nativo Linux, por meio do gerador versionado e da validação CycloneDX CLI. Nenhum build, teste ou execução de binário upstream ocorreu. Perfis de outros targets/features, artefatos distribuídos e revisão jurídica seguem pendentes. Nenhuma nota, seleção, adoção ou arquitetura muda; Gate A00 permanece PENDENTE.

Próximo passo: ampliar a cobertura de SBOM para outros candidatos, targets e features conforme o escopo do gate A00; o método e a saída nativa Freenet estão em [P217](A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md).
