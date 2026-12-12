# A00 P92 — origem e publicação AUR do FIPS

Data: 11/12/2026

Estado: revisão estática dos arquivos AUR e workflows no commit FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353` (`v0.5.3`). Nenhum workflow, build, teste ou publicação AUR foi executado; estado atual dos pacotes AUR, tags, permissões e secrets não foi consultado.

## Conclusão

O fluxo do pacote de release `fips` tem gates úteis: compila e faz lint do checkout, publica somente após um gate de build/lint, compara o SHA da tag ao commit examinado e espera sucesso dos workflows de pacote antes de publicar. O PKGBUILD resultante recebe um BLAKE2 do tarball GitHub que os usuários baixarão. A ação de publicação está fixada por SHA e usa uma chave SSH guardada como secret.

Há uma janela condicional entre validar a tag e calcular o BLAKE2. O workflow compara tag e SHA antes de aguardar os outros workflows; depois da espera, `patch-pkgbuild.sh` baixa o arquivo por nome da tag e registra seu hash, sem resolver novamente a tag e comparar com o SHA aprovado. Se a tag puder mudar nesse intervalo, a receita AUR pode fixar uma fonte diferente da que passou pelos gates. Nenhuma mudança de tag foi observada; a possibilidade prática depende de regras externas de imutabilidade/proteção que não foram examinadas.

O pacote de desenvolvimento `fips-git` é deliberadamente móvel: seu `source` aponta para o GitHub Git, usa `SKIP` para esse checkout VCS e não fixa um commit. O workflow publica após lint de `namcap`, mas não constrói esse pacote. O gatilho manual não limita explicitamente a publicação ao branch `master`; o job de publicação aceita qualquer `workflow_dispatch` que passe pelo lint. O risco operacional depende de quem pode disparar o workflow e da proteção de branches e secrets do repositório.

Classificação: P92 encontrou controles positivos no fluxo AUR de release e lacunas condicionais de vínculo entre tag, fonte e autorização da publicação. Não há evidência de tag movida, execução de código não aprovado ou comprometimento de chave; não é uma vulnerabilidade confirmada.

## Evidência observada

- No fluxo `fips`, `aur-build` registra o commit compilado/lintado. O build é feito a partir de um `git archive` local desse checkout; os scripts documentam que o teste de namcap e o pacote resultante são gateados. O workflow usa container Arch e a saída `linted` é comparada pelo job de publicação.
- O job de release aceita uma tag estável disparada por push ou `workflow_dispatch`. Antes da publicação, resolve a tag, faz checkout dela, recusa SHA diferente do commit testado, e espera que os workflows `package-*.yml` da tag e SHA terminem com sucesso.
- A publicação de release altera o PKGBUILD de template: baixa `https://github.com/<repo>/archive/<tag>.tar.gz`, calcula BLAKE2 desse conteúdo e grava o hash no arquivo publicado. O PKGBUILD final referencia a URL versionada e verifica o BLAKE2; os dois arquivos de suporte locais também recebem hashes calculados. O template versionado contém `SKIP` para o tarball até ser patchado pelo workflow.
- O hash do arquivo baixado é uma âncora de integridade para builds posteriores do AUR, mas não prova independentemente que o arquivo baixado após a espera continua sendo a árvore do SHA que passou pelos gates. O código não reconsulta o SHA da tag antes ou depois de calcular esse BLAKE2.
- A ação de deploy AUR está fixada no commit `abe8ac26b51011c88be58c8809fd2ac674068ea5`; o SSH privado vem do secret `AUR_SSH_PRIVATE_KEY`. A configuração e o principal associado a essa chave não estão visíveis no checkout.
- `fips-git` clona a branch atual do repositório upstream e não define um commit fixo. O workflow atualiza hashes dos arquivos de suporte, executa `namcap` no PKGBUILD e publica após o lint; um comentário do próprio workflow explica que ele não constrói `fips-git`. O job de publicação para em pull requests, mas, em execução manual, não há condição YAML explícita exigindo `refs/heads/master`.

## Recomendações para fechar a evidência

- Revalidar a referência da tag após a espera dos workflows e imediatamente antes do hash/publicação; falhar se o commit não for o SHA que passou pelos gates. Alternativamente, obter a fonte por SHA imutável e vincular o PKGBUILD e um recibo de build a esse SHA.
- Para `fips-git`, limitar a publicação manual ao branch protegido `master` e revisar quem pode iniciar o workflow e acessar o secret SSH.
- Conferir no GitHub proteção de tags/branches, aprovação de ambientes, permissões de colaboradores e escopo/rotação da chave AUR; esses dados não são verificáveis pelo commit fonte.

## Limites

- AUR, GitHub Actions e o serviço de deploy são externos; não foram consultados estado, histórico, configuração, eventos nem commits publicados nos repositórios AUR.
- Não foi validada a identidade da chave SSH, assinatura de tags ou comportamento interno da ação de deploy além da referência fixada no YAML. P31 cobre a fronteira de assinatura de tags; P91 cobre os assets de release GitHub/OpenWrt.
- Os workflows declararem build, lint e testes não prova que execuções reais tenham passado. Nenhum comando externo ou script de empacotamento foi executado nesta revisão.
- Não atribuí nota, severidade ou adoção. A00 permanece PENDENTE.

## Referências fixadas

- FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`: [checkout e SHA compilado/lintado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/aur-publish.yml#L54-L82); [tarball local e lint/build declarado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/aur-publish.yml#L140-L185); [condições, igualdade do SHA, espera e publicação](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/aur-publish.yml#L207-L310).
- [Gate de sucesso dos workflows por tag/SHA](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/aur/await-package-runs.sh#L1-L126); [patch do PKGBUILD e cálculo do BLAKE2](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/aur/patch-pkgbuild.sh#L28-L76); [URL versionada e hash placeholder do pacote release](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/aur/PKGBUILD#L1-L20).
- `fips-git`: [gatilhos e job de publicação manual](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/aur-publish-git.yml#L1-L84); [fonte Git móvel e `SKIP` do checkout VCS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/aur/PKGBUILD-git#L1-L21).
- [P31 — fronteira de assinatura de release](A00-P31-RELEASE-SIGNING-BOUNDARY-2026-12-11.md); [P91 — artefatos dos releases GitHub/OpenWrt](A00-P91-FIPS-RELEASE-ARTIFACT-TRUST-REVIEW-2026-12-11.md).
