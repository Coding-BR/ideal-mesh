# A00 P283 — cadeia de assinatura híbrida Freenet e gate de compatibilidade

Data: 14/12/2026. Gate A00 continua PENDENTE; nenhuma nota ou seleção muda.

## Objetivo, escopo, risco, interfaces e critérios

Rastrear o caminho do manifesto de release até SHA256SUMS.txt.sigset, incluindo os conjuntos de chaves confiáveis, os bloqueios de publicação e o teste de compatibilidade com versões já instaladas. O objetivo é fechar a evidência que P281 deixou em aberto sobre a geração e a validação do asset.

Escopo: leitura dos fontes fixados no commit 725d894a545d5c80abed12f53253413d800f336f, tag v0.2.177; leitura somente dos metadados e logs públicos do workflow Build and Cross-Compile 49001803660 e do canário 49001803660; comparação com as regras de Gate A00 do Ideal Mesh.

Risco central: uma assinatura que não corresponda ao conjunto de chaves embutido, uma mudança incompatível no formato/verificador, ou uma publicação com chaves placeholder pode tornar a atualização insegura ou impedir que nós existentes recebam releases. Interfaces externas observadas: SHA256SUMS.txt, SHA256SUMS.txt.sig, SHA256SUMS.txt.sigset e o CLI freenet verify-release. Nenhum código do Ideal Mesh foi alterado.

Critérios de aceite da revisão: identificar bytes/domínio/algoritmos assinados; localizar como as chaves placeholder são bloqueadas; acompanhar assinatura, upload e validação pelo binário atual e por binários anteriores; confrontar a configuração com a execução pública observável; registrar lacunas que permanecem. Não executei scripts, testes ou builds do upstream.

## Evidência e fluxo observado

### Formato e política de confiança

No commit fixado, release_keys.rs define SHA256SUMS.txt como o manifesto e SHA256SUMS.txt.sigset como a assinatura híbrida sobre os bytes exatos do manifesto, sob o domínio freenet-core release SHA256SUMS v1. O conjunto obrigatório é Ed25519 mais ML-DSA-87. Um conjunto embutido de release ou o conjunto de recuperação precisa validar todos os algoritmos obrigatórios; misturar assinaturas de conjuntos distintos não satisfaz essa regra. O verificador de produção falha se faltar um algoritmo obrigatório ou se não houver conjunto confiável que valide tudo.

O conjunto de release combina a chave Ed25519 já usada pela assinatura legada com uma chave ML-DSA-87 derivada do segredo FREENET_RELEASE_PQ_SIGNING_SEED no ambiente de release. O conjunto de recuperação usa Ed25519 e ML-DSA-87 derivados de outro seed offline. O arquivo SHA256SUMS.txt.sig continua publicado para nós anteriores e para instaladores, gateway e Docker; ele não substitui o verificador híbrido do updater atual.

A documentação do próprio verificador registra uma restrição importante: Checksums::parse em versões antigas é permissivo e pode interpretar a mensagem Ed25519 enquadrada como manifesto. Por isso a chave Ed25519 de release só pode assinar o manifesto do release ou a fixture explicitamente não instalável. O gate fixture-manifest recusa nomes de assets reais; os testes-fonte do gate conferem esse bloqueio e o fluxo de publicação.

### Geração e gates de publicação

No workflow release.yml, o preflight live exige a presença do segredo Ed25519, a presença do seed pós-quântico e a execução de scripts/check-release-keys.sh. Esse script exige que o marcador PLACEHOLDER-KEYS-DO-NOT-RELEASE esteja ausente, rejeita os dois digests conhecidos de placeholder, exige keysets não vazios e recusa keysets release/recovery idênticos. A conferência de presença não prova custódia; a ferramenta de assinatura ainda valida o resultado contra o keyset público comprometido no source.

O workflow cross-compile.yml primeiro gera SHA256SUMS.txt a partir dos assets. Para a assinatura legacy, OpenSSL assina os bytes exatos do manifesto e grava SHA256SUMS.txt.sig. Para o .sigset, freenet-release-sign produz a mensagem Ed25519 enquadrada, OpenSSL assina essa mensagem, e a ferramenta cria a entrada ML-DSA-87, combina as entradas e verifica o conjunto contra release-keyset.bin antes de gravar SHA256SUMS.txt.sigset. O passo de upload falha se qualquer um dos dois arquivos de assinatura estiver ausente ou vazio.

Depois do upload ao draft, o workflow baixa os assets servidos pelo GitHub para uma pasta nova e chama verify-release no binário do release, exigindo o keyset release. A seguir, o script release-sigset-gate.sh chama a mesma interface nos binários dos releases anteriores. Para uma release híbrida nova, ele verifica o predecessor publicado e, quando mais novo que o primeiro release híbrido, também o release híbrido publicado mais antigo. Pular o predecessor é permitido apenas durante a janela curta de transição do primeiro híbrido; pular depois disso faz o gate falhar.

### Execução pública de v0.2.177

A API pública lista o workflow Build and Cross-Compile no SHA fixado com conclusão success. Os logs do job Attach binaries to GitHub release registram: a checagem dos keysets não placeholder passou; a ferramenta escreveu o sigset de 4.703 bytes e confirmou que ele verifica contra release-keyset.bin; o binário recém-compilado verificou os bytes baixados do draft como Ed25519 + ML-DSA-87; o binário v0.2.176 verificou a mesma assinatura; e o binário v0.2.172, primeiro release híbrido, também a verificou. O job publicou os assets após esses passos.

O job Auto-update self-update canary registra v0.2.176 -> v0.2.177: a release listou manifesto, .sigset e .sig; o binário anterior baixou e verificou a nova versão, saiu com o código de instalação esperado e instalou v0.2.177. O job e o workflow concluíram com success. Isso é evidência de compatibilidade nessa transição específica, não uma reprodução independente desta revisão.

## Limites e riscos restantes

- O caminho normal observado assinou com o conjunto release. A chave de recuperação permaneceu offline e não participou desta publicação. Os binários verificaram a fixture pública de recovery durante o cross-compile, mas não há evidência aqui de um ensaio real de recuperação, rotação ou custódia offline.
- Os logs e a API pública mostram os passos como success; não demonstram como a chave offline é armazenada, quem controla a cerimônia, a segurança da conta/runner, a reprodutibilidade do build ou um procedimento de resposta a comprometimento.
- Não baixei nem verifiquei independentemente o asset. A validação do asset publicado foi feita pelo pipeline público conforme os logs consultados. Não rodei os testes unitários ou release-sigset-gate_test.sh localmente.
- P281 permanece aplicável: install.sh e install.ps1 da release não consomem .sigset. O instalador shell ainda pode prosseguir sem autenticar o manifesto; P149 segue aberto. A verificação híbrida comprovada aqui cobre o updater Rust e o canário de autoatualização, não o bootstrap shell/Windows.
- A revisão estática dos testes-fonte encontrou casos para mistura de keysets, algoritmo obrigatório ausente, assinatura adulterada, chave errada, manifesto/domínio alterado e estrutura inválida. Ler esses testes não equivale a executá-los.

## Resultado

P283 fecha a trilha documental do release v0.2.177 da preflight de keys até a validação do draft com os binários atual, predecessor e primeiro release híbrido. Os logs públicos também mostram o canário v0.2.176 -> v0.2.177 concluído. Para esse caminho, há evidência de que os gates foram executados no release específico, além da configuração-fonte. Isso não encerra P149, não certifica custódia da chave offline e não constitui auditoria completa de Freenet.

Sem mudança de nota, seleção, ADR, snapshot ou arquitetura do Ideal Mesh. Gate A00 continua PENDENTE. Nenhum teste ou build foi executado localmente.

## Fontes fixadas e evidência pública

- [release_keys.rs no commit da tag v0.2.177](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/update/release_keys.rs) — domínio, algoritmos obrigatórios, keysets, regra de verificação e restrição da chave Ed25519.
- [release-sign/src/main.rs no commit fixado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/release-sign/src/main.rs) — assinatura e auto-verificação da saída.
- [update.rs no commit fixado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/update.rs) — interface verify-release e carregamento dos assets.
- [release.yml no commit fixado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/release.yml) e [cross-compile.yml no commit fixado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/cross-compile.yml) — preflight, assinatura, upload, validação do draft e gate de versões anteriores.
- [check-release-keys.sh](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/check-release-keys.sh), [release-sigset-gate.sh](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/release-sigset-gate.sh) e [release-sigset-gate_test.sh](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/release-sigset-gate_test.sh) — guardas de placeholder, compatibilidade e testes-fonte não executados nesta revisão.
- [Workflow público Build and Cross-Compile](https://github.com/freenet/freenet-core/actions/runs/49001803660), [job de assinatura/publicação](https://github.com/freenet/freenet-core/actions/runs/49001803660/job/150728712948) e [canário de autoatualização](https://github.com/freenet/freenet-core/actions/runs/49001803660/job/150732811338) — resultados e logs consultados em 14/12/2026.
- [Release v0.2.177 e lista de assets](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) — publicação concluída em 12/12/2026; manifesto, assinatura legacy e sigset estão listados.
