# A00 P189 — fronteira de confiança do review Claude em pull requests Freenet

Data: 12/12/2026 (America/Sao_Paulo). A execução de review consultada iniciou às 21:46 BRT.

## Objetivo e escopo

Explicar o aviso `allowed_non_write_users='*'` mostrado no check Claude PR Rule Review da PR Freenet #6829 e revisar estaticamente as proteções relevantes do workflow que recebe diffs de PRs públicos.

**Fontes fixadas:** workflow `.github/workflows/claude-pr-review.yml` no base `c5f6a27ac3edb3d37284f4fe73795a2d46043dfc`, execução Actions `49047464993` associada ao head `cb16e61` e documentação pública da action Anthropic consultada no momento da revisão. Não executei workflow, action, script, teste, nem código da PR.

## Evidência estática

| Fronteira | Evidência no workflow/base | Consequência e limite |
|---|---|---|
| Evento e credenciais | `pull_request_target` atende PRs de forks com secrets do repo disponíveis. O job declara `contents: read`, `pull-requests: write`, `issues: write` e `statuses: write`; a action recebe `CLAUDE_CODE_OAUTH_TOKEN` e `GITHUB_TOKEN`. | É um job sensível a prompt injection, sem `contents: write`, mas com escopo de escrita sobre pull requests, issues e statuses. |
| Dados do autor do PR | A etapa confiável busca o objeto commit, calcula `git diff` com `--no-ext-diff --no-textconv` e grava título, patch, lista de arquivos e commits em `.pr-review-tmp`. O checkout normal permanece na base; o diff não é materializado como árvore de trabalho. O prompt manda tratar esses arquivos como conteúdo não confiável. | A análise lê o diff sem compilar ou executar o código enviado pelo PR. A própria entrada textual ainda pode tentar influenciar a avaliação do modelo. |
| Ferramentas do modelo | A action restringe ferramentas a `Read,Glob,Grep`, usa `--strict-mcp-config` e nega Bash, Write/Edit, Web, Task/Agent e demais ferramentas. Regras de leitura negam `/proc`, `/sys`, `/dev`, `/tmp`, arquivos de configuração/credenciais e diretórios temporários do runner. O checkout desliga `persist-credentials`. | Reduz os caminhos de execução e de leitura direta dos tokens, mas não transforma um modelo sujeito a prompt injection em uma fronteira de segurança comprovada. |
| Efeitos escritos | Uma etapa `actions/github-script` confiável publica/atualiza o comentário de review e status a partir do arquivo de saída; o Claude não recebe ferramentas de escrita do repositório. | Conteúdo enganoso no comentário/status continua sendo um risco de integridade do review, não foi observada escrita de código ou exfiltração. |
| Tag da action | O workflow usa `anthropics/claude-code-action@v1`, não uma referência SHA imutável. | A atualização do código de terceiro continua parte da cadeia de confiança do job com secrets. Não há evidência de alteração maliciosa neste caso. |

O check `Claude PR Rule Review` da cabeça `cb16e61` concluiu com status **Success** e uma anotação de segurança do próprio action: o teste de permissão de escrita do autor foi ignorado porque `allowed_non_write_users='*'`. A documentação da Anthropic classifica esse input como arriscado e recomenda limitar as ferramentas e permissões. O aviso confirma a configuração deliberada; sozinho, não demonstra bypass de shell nem exposição de segredo. O workflow documenta essa ameaça e suas mitigações. Os checks `Claude Rule Review` e `Fmt` também aparecem como concluídos com sucesso para essa cabeça. A PR #6829 continua aberta. Isso não substitui revisão humana nem valida o instalador.

O comentário antigo do bot na conversa #6829 descreve incompatibilidade entre testes de release e Gate B. Ele corresponde ao diff anterior: o commit seguinte `cb16e61` restaurou aqueles dois testes à base; o diff agregado observado ficou nos dois scripts do instalador. A página de conversa ainda mostrava um estado de um commit, enquanto a página de checks identificava dois commits e a execução `cb16e61`; por isso, a anotação antiga não é evidência de falha no diff agregado atual.

## Avaliação e resultado A00

O aviso da action é coerente com o risco documentado de executar o Claude em `pull_request_target` para autores sem permissão de escrita. No SHA auditado, há controles explícitos em camadas: não executar o head, ferramenta de leitura limitada, isolamento das regras confiáveis, negação de caminhos de credenciais e token não persistido no checkout. Não encontrei na leitura estática uma rota confirmada para executar o código do PR, escrever arquivos/commits com o modelo ou ler os tokens negados. Também não observei incidente de prompt injection ou exfiltração.

Permanece uma fronteira condicional: a entrada do modelo é controlada em parte pelo PR e o job conserva credenciais para publicar status/comentário. O modelo pode produzir uma análise incorreta ou um comentário/status enganoso; a própria configuração trata o review como advisory e aponta revisão humana como backstop. A action é referenciada pela tag mutável `@v1`, o que mantém a cadeia de fornecimento da action no conjunto de controles confiados.

**Classificação limitada:** aviso de configuração e risco residual de CI assistida por modelo; sem vulnerabilidade explorável confirmada neste recorte, sem CVSS, sem adoção ou mudança de arquitetura. O Gate A00 permanece PENDENTE e a matriz segue N/D.

## Fontes

- [Workflow Claude PR Review na base auditada](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/.github/workflows/claude-pr-review.yml#L2144-L2205)
- [Permissões do job e checkout confiável](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/.github/workflows/claude-pr-review.yml#L2368-L2407)
- [Etapas de diff confiável e leitura limitada](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/.github/workflows/claude-pr-review.yml#L2652-L2715)
- [Action, allowlist e regras de leitura](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/.github/workflows/claude-pr-review.yml#L2800-L2985)
- [Comentário/status publicados por etapa confiável](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/.github/workflows/claude-pr-review.yml#L3160-L3187)
- [Execução Claude PR Rule Review para #6829](https://github.com/freenet/freenet-core/actions/runs/49047464993)
- [PR #6829 e histórico visível](https://github.com/freenet/freenet-core/pull/6829)
- [Documentação de segurança da action Anthropic](https://github.com/anthropics/claude-code-action/blob/main/docs/security.md)
- [GitHub Docs — evento `pull_request_target`](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request_target)
