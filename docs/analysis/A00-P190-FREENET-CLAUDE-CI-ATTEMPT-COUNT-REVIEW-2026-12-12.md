# A00 P190 — contador de tentativas do Claude CI na PR Freenet #6316

Data: 12/12/2026 (America/Sao_Paulo). Revisão estática, sem execução do workflow.

## Objetivo e escopo

Verificar o defeito descrito na PR #6316, comparar o fluxo da `main` atual com a correção proposta e delimitar o efeito no pipeline de CI.

**Fontes fixadas:** `.github/workflows/ci.yml` na `main` observada em `825ee447e15542ae51708069682b24802a01a0cb` e no head `d97590e4074d0bb68829dd5d8c168b9b32f808fb` da PR. Não executei workflow, script ou testes, nem alterei o projeto Freenet.

## Evidência estática

No job `claude-ci-analysis`, a etapa `Check Claude fix attempt count` conta marcadores dos últimos dez commits com:

```bash
ATTEMPT_COUNT=$(git log -10 --pretty=%B | grep -c "🤖 Claude CI fix attempt" || echo "0")
```

Quando não há marcador, `grep -c` escreve `0` e retorna status 1. O fallback `echo "0"` escreve outro zero, então a variável contém duas linhas. A condição numérica `-ge` é avaliada como falsa dentro do `if`; o ramo `else` então tenta usar o valor multilinha na expressão aritmética de `NEXT_ATTEMPT`, que falha. Assim, o caminho de primeira tentativa não chega à action `Run Claude CI Fix`. Com pelo menos um marcador, `grep -c` retorna sucesso e não usa o fallback.

O head `d97590e` muda apenas o fallback para `|| true`. Como `grep -c` já escreve `0`, a substituição de comando passa a conter um único número tanto com zero quanto com uma ou mais correspondências. A alteração também é compatível com o pipeline padrão do GitHub Actions, que usa `bash -e -o pipefail` para passos shell em Linux. O patch não altera o limite de duas tentativas, o recorte dos últimos dez commits ou as permissões da action.

A descrição da PR relata uma reprodução manual em `bash -e` antes e depois da alteração e informa que não há teste de regressão nem execução do job completo, que depende do rótulo `claude-debug` e de falha de CI. A reprodução é evidência declarada pelo autor; não a repeti. O mantenedor comentou que a correção estava correta e adicionou `test-exempt`, justificando que o trecho é shell inline no workflow e que extraí-lo seria fora do escopo deste patch.

Na consulta atual, a PR permanece aberta. A aba Checks mostra anotações de permissão do Claude Rule Review e sucesso desse review em 22/11; isso não confirma o resultado de todos os checks obrigatórios após o fechamento/reabertura de 02/12. O comentário do mantenedor nessa data ainda condicionava o merge à assinatura do CLA e ao CI verde. Portanto, o estado atual de aprovação completa do CI não foi confirmado.

## Avaliação e resultado A00

A correção proposta é adequada ao defeito observado e mantém um escalar para zero, uma ou várias correspondências. O impacto identificado é de disponibilidade do caminho opcional de reparo assistido por Claude em PRs com falha de CI e rótulo `claude-debug`; não é uma falha do protocolo ou do runtime Freenet. Não há evidência de que o job tenha executado uma correção parcialmente ou alterado código antes de falhar.

**Classificação limitada:** falha de fluxo de CI corrigida por mudança de uma linha; sem vulnerabilidade de segurança confirmada, sem CVSS, sem decisão de adoção ou mudança arquitetural. O estado dos checks obrigatórios e o merge permanecem não confirmados. Gate A00 permanece PENDENTE e a matriz segue N/D.

## Fontes

- [PR #6316 e descrição do problema, reprodução declarada e discussão](https://github.com/freenet/freenet-core/pull/6316)
- [Checks da PR #6316](https://github.com/freenet/freenet-core/pull/6316/checks)
- [Workflow `ci.yml` na main observada, SHA `825ee44`](https://github.com/freenet/freenet-core/blob/825ee447e15542ae51708069682b24802a01a0cb/.github/workflows/ci.yml#L1864-L1877)
- [Workflow `ci.yml` no head da PR, SHA `d97590e`](https://github.com/freenet/freenet-core/blob/d97590e4074d0bb68829dd5d8c168b9b32f808fb/.github/workflows/ci.yml#L1670-L1684)
