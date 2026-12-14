# A00 P284 — recuperação manual e rotação da assinatura híbrida Freenet

Data: 14/12/2026. Gate A00 continua PENDENTE; nenhuma nota ou seleção muda.

## Objetivo, escopo, risco, interfaces e critérios

Avaliar se o procedimento de recuperação da chave de release é executável a partir dos controles documentados, como a assinatura de recuperação preserva a atualização de nós antigos, e o que a evidência pública realmente mostra. O foco é a recuperação offline descrita em docs/RELEASING.md, não a assinatura normal reavaliada em P283.

Escopo: source atual de freenet-core/main observado no commit fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0; release publicada v0.2.177 e seus logs públicos, commit 725d894a545d5c80abed12f53253413d800f336f; scripts, fixtures, workflows e runbooks correspondentes. A leitura de main descreve o procedimento atual; o run da v0.2.177 é somente evidência de controle normal, não execução de recuperação.

Risco central: a recuperação depende da disponibilidade e integridade de um segredo offline e de execução humana correta entre asset, manifesto, assinatura, validação em binários antigos e publicação. Interfaces observadas: recovery-keyset.bin, SHA256SUMS.txt, SHA256SUMS.txt.sigset, eventual .sig/.sshsig, verify-release --expect recovery e o gate de autoatualização. Não alterei chaves, confiança, criptografia, código ou arquitetura.

Critérios de aceite da revisão: rastrear a criação e verificação da chave offline; relacionar cada etapa manual aos guards no workflow e ao verificador; conferir a regra de rotação e os efeitos nos nós antigos; verificar se a proveniência da ferramenta offline está especificada; distinguir fonte/runbook de execução observada; listar as evidências humanas/configuração que permanecem ausentes. Nenhum script, teste ou build foi executado.

## Evidências

### Chave e custódia

No source fixado, o updater inclui release-keyset.bin e recovery-keyset.bin no binário e exige que um deles valide todos os algoritmos obrigatórios, Ed25519 e ML-DSA-87. O signer aceita um seed de 32 bytes; no caminho recovery, --derive-ed25519 deriva as duas chaves do mesmo seed. A ferramenta confere o conjunto criado contra o keyset público indicado antes de escrever o sigset. A documentação pede criar e assinar a fixture recovery offline, guardar somente o keyset público e a fixture assinada no repositório, e registrar em notas privadas o responsável, o meio e a quantidade de cópias do seed.

As instruções descrevem um responsável nomeado como detentor do seed, mas as notas privadas de custódia não estão neste repositório nem foram consultadas. Portanto não confirmei localização, meio, quantidade, isolamento, acesso, redundância, quorum, recuperação em desastre ou rotação periódica. Como as duas chaves derivam do mesmo seed, sua perda ou exposição afeta o conjunto recovery inteiro; não encontrei no material público um segundo fator ou um limiar de aprovação criptográfico.

Há uma lacuna de proveniência da ferramenta: docs/RELEASING.md manda executar freenet-release-sign na máquina offline, mas não especifica como obter ou autenticar esse binário. O workflow compila a ferramenta para o fluxo normal; o artefato unsigned-release-assets de recuperação não a inclui, e o runbook não fixa hash, origem/build reproduzível, toolchain ou atestação para validar o executável antes de fornecer o seed. Isso deixa a confiança operacional no signer sem procedimento documentado; não é evidência de comprometimento.

### Procedimento manual de recuperação

docs/RELEASING.md identifica o caminho como MANUAL e declara que nenhuma entrada de workflow o automatiza. Para que um corte ainda produza tag, draft e os assets antes da assinatura, a instrução manda impedir a assinatura com a chave velha. Se o segredo foi apagado, a validação de release.yml para antes de criar qualquer coisa; por isso a instrução manda colocar temporariamente um valor dummy que não seja uma PEM nem 64 hexadecimais. O preflight do workflow checa presença, enquanto os passos posteriores de assinatura realmente tentam interpretar e validar a chave/seed; os passos falham e o artefato unsigned-release-assets é carregado sob if: failure().

O artefato contém os assets, SHA256SUMS.txt e as assinaturas legadas que já tiverem sido criadas; o workflow fixa retenção de 14 dias. O runbook exige comparar o hash do manifesto com a linha impressa no log do workflow e executar sha256sum -c antes de assinar offline. A ferramenta grava SHA256SUMS.txt.sigset com o conjunto recovery e valida a saída contra recovery-keyset.bin. Se a assinatura .sig ou .sshsig estiver presente, a instrução manda verificá-la contra a chave pública atual e remover qualquer assinatura inválida ou feita por chave retirada.

Após upload ao draft, a instrução exige que o binário novo, o predecessor e o híbrido publicado mais antigo verifiquem o draft com --expect recovery. Depois pede rodar manualmente scripts/auto-update-canary.sh preflight e obter exit 0; só então publicar os crates, executar o gate de tempo QUIC e retirar o draft. O próprio documento esclarece que este preflight substitui a checagem do Step 4 de scripts/RELEASE_RECOVERY.md, que depende da conclusão de um job CI inexistente no fluxo manual. A separação está explicitada, mas o procedimento continua sujeito a vários passos operacionais fora do workflow.

### Rotação e compatibilidade

Na perda da chave online, o primeiro release R deve levar o novo release-keyset.bin embutido, mas ser assinado pelo conjunto recovery. Os binários anteriores conhecem a chave recovery e podem aceitar R; eles não conhecem a nova chave release. Por isso uma assinatura apenas pela chave nova falha intencionalmente no gate do release híbrido mais antigo. A sequência documentada mantém releases assinados pelo conjunto recovery até que R tenha adoção suficiente; então a equipe eleva PQ_SIGNING_FIRST_VERSION para R em release_keys.rs e release-sigset-gate.sh. Nós anteriores a R deixam de ser cobertos pelo gate e precisam de reinstalação manual.

A decisão de interromper a proteção de nós anteriores depende do critério “adotado o suficiente”; o documento não define um limiar, medição ou autoridade de aprovação. Essa decisão não é um detalhe automático do gate: ela altera quais versões serão aceitas como baseline para os próximos releases.

### Evidência dinâmica disponível e ausente

Os testes-fonte incluem fixtures release e recovery; os jobs de compilação do source consultado chamam verify-release --expect recovery nos binários por alvo, e release-sigset-gate_test.sh confere que o script passa o papel recovery ao verificador. Isso cobre fixtures públicas e wiring estático, não uma assinatura feita com o seed offline real.

No run público da release v0.2.177, a assinatura normal foi produzida e validada, os gates com versões antigas e o canário passaram, mas o passo Keep the unsigned release assets for manual recovery signing aparece como skipped. Não localizei nessa evidência um release assinado com recovery, um ensaio de perda de segredo, uma execução manual do preflight recovery ou a decisão real de rotação.

docs/RELEASING.md também declara que os segredos online são repository secrets, fora de um ambiente com reviewer obrigatório, e alerta que quem pode enviar branch e disparar workflow pode acessar secrets por workflow próprio; o texto diz que um ambiente restrito a refs protegidas seria necessário e ainda não existe. A configuração de GitHub Actions do repositório não foi inspecionada por esta API, então isso é um risco reconhecido pela documentação e uma configuração pendente de verificação, não uma confirmação independente da política efetiva.

## Resultado e pendências

P284 encontra um procedimento manual detalhado para assinatura recovery e uma regra de rotação compatível com binários antigos. O source oferece fixture verificável e a ferramenta recusa gravar uma assinatura que não combine com recovery-keyset.bin. Isso não demonstra que a recuperação offline já foi ensaiada. O run público consultado cobriu somente assinatura normal.

Para fechar este ponto do Gate A00 ainda faltam: revisão humana especializada do modelo de custódia e do risco de secrets de CI; procedimento para obter e validar o signer offline antes de expor o seed; evidência controlada de recuperação sem sementes reais de produção; registro de autoridade e critério mensurável para elevar PQ_SIGNING_FIRST_VERSION; inspeção das configurações de GitHub Actions/protected refs; e confirmação de que artefatos necessários podem ser recuperados dentro do prazo de 14 dias. P149 continua aberto para bootstrap e instalações legacy.

Sem mudança de nota, seleção, ADR, snapshot ou arquitetura do Ideal Mesh. Gate A00 permanece PENDENTE. Nenhum teste ou build local foi executado.

## Fontes fixadas

- [docs/RELEASING.md no main fixado](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/docs/RELEASING.md) — cerimônia, recovery manual, limitações de secrets e regra de rotação.
- [release-sign/src/main.rs](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/crates/release-sign/src/main.rs), [release_keys.rs](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/crates/core/src/bin/commands/update/release_keys.rs) e [update.rs](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/crates/core/src/bin/commands/update.rs) — derivação, auto-verificação e verificação do conjunto recovery.
- [cross-compile.yml](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/.github/workflows/cross-compile.yml) e [release.yml](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/.github/workflows/release.yml) — preflight, falha de assinatura, artefato manual e gates normais.
- [release-sigset-gate.sh](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/scripts/release-sigset-gate.sh), [release-sigset-gate_test.sh](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/scripts/release-sigset-gate_test.sh), [scripts/RELEASE_RECOVERY.md](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/scripts/RELEASE_RECOVERY.md) — gate com papel recovery e procedimento de publicação após falha.
- [Run público da v0.2.177](https://github.com/freenet/freenet-core/actions/runs/49001803660/job/150728712948) — a recuperação não ocorreu neste corte: artefato unsigned-release-assets skipped; assinatura release e gates normais passaram.
- [Release v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) — versão pública usada como evidência do caminho normal.
