# A00 P31 — fronteira das chaves de assinatura Freenet

Data: 11/12/2026.

Commit lido: Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. Leitura estática de `cross-compile.yml`, `release.yml`, `docs/RELEASING.md`, `release-sigset-gate.sh`, `check-release-keys.sh` e da CLI `freenet-release-sign`. Nenhum comando foi executado.

## Caminho normal de release por tag

- `attach-to-release` só roda em refs `refs/tags/v*`. Antes de receber as chaves, ele verifica os keysets embutidos contra placeholders e compila `freenet-release-sign` com `--locked`.
- Em etapas posteriores, a chave Ed25519 é gravada em arquivo temporário modo `0600`, usada pelo OpenSSL e removida; a seed PQ entra no processo do signer por variável de ambiente. O signer documenta leitura zeroizada e verifica a assinatura produzida contra o keyset público versionado.
- A etapa seguinte usa o binário da versão anterior para verificar o manifesto e a assinatura híbrida, antes de publicar. O fluxo também preserva o `.sig` Ed25519 para clientes antigos.
- O material de recuperação é separado e a documentação o mantém offline, fora da CI.

Nesta rota de tag, a compilação do signer ocorre antes da injeção dos segredos de assinatura. Isso reduz a exposição do material secreto aos build scripts nesse passo, embora não substitua a validação das permissões, refs e identidade Azure já destacadas em P30.

## Caminho manual de validação (`workflow_dispatch`)

O job `verify-signing-key` roda somente em dispatch manual. A documentação de release instrui despachar `cross-compile.yml` no branch em que o keyset novo foi commitado. O job testa a chave Ed25519, faz checkout da ref do evento e depois tem uma etapa cujo ambiente contém tanto `FREENET_RELEASE_SIGNING_KEY` quanto `FREENET_RELEASE_PQ_SIGNING_SEED`; dentro dessa mesma etapa executa `cargo build --release --locked -p freenet-release-sign` e o signer.

Antes de assinar, `release-sigset-gate.sh fixture-manifest` só aceita linhas com SHA-256 e o nome literal `release-signature-fixture-not-installable`. Os manifestos de exemplo e o artefato resultante são fixtures; a configuração não os envia como release instalável. O arquivo privado Ed25519 é temporário e o artefato contém assinaturas de teste e informação pública do keyset.

## Avaliação da fronteira

No dispatch manual, Cargo compila o código do branch e executa build scripts enquanto as duas chaves estão no ambiente da etapa. Processos-filhos podem ler variáveis de ambiente; portanto essa etapa dá ao código compilado acesso potencial aos segredos, antes de o signer ser chamado. Não encontrei evidência de que alguma dependência os exfiltre, e não afirmo vazamento: é uma exposição estática que depende da ref escolhida e das permissões/configurações reais do GitHub.

Antes de usar esse fluxo com chaves reais, revisão humana deve confirmar refs protegidas e aprovação efetiva para dispatch, e avaliar separar a compilação do signer da etapa que injeta segredos. A documentação pede um branch com keyset, mas os YAML não impõem uma allowlist de branch para `verify-signing-key`; as regras do repositório/ambiente não foram consultadas. A proteção do manifesto limita o que pode ser assinado, mas não impede outro código executado na etapa de ler o ambiente.

## Limites

Esta revisão não consultou configurações dos secrets, regras de proteção do GitHub, logs/runs, configuração federada do Azure ou código de todas as dependências de build. A assinatura ponta a ponta e os gates não foram executados. Sem alteração upstream, build, teste, nota ou adoção; gate A00 permanece PENDENTE.
