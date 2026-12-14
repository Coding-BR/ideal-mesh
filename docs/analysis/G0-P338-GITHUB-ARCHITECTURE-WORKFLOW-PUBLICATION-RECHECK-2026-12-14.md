# G0 P338 — rechecagem de publicação do workflow de arquitetura

Data: 14/12/2026. **Verificação read-only de estado Git local e remoto; nenhum workflow, build ou teste foi iniciado nesta rechecagem.**

## Objetivo e aceite

Reconciliar a nota do baseline sobre o envio do workflow com o estado atual do repositório público. O aceite exige confirmar presença no branch principal local e remoto e comparar a identidade do blob do arquivo.

## Evidência

- Repositório remoto: Coding-BR/ideal-mesh, remoto origin, branch main.
- HEAD local e refs/heads/main remoto apontam para 903e0f39667a52353ea07af265a0cbc23087e1f1, commit P337.
- .github/workflows/architecture.yml existe no checkout local e consta na árvore recursiva de origin/main.
- git hash-object local e git rev-parse origin/main:.github/workflows/architecture.yml retornam o mesmo blob SHA-1: 7a35b6ce511a2ff6e6f0aa55e1f73c83c4afd227. O arquivo local tem SHA-256 1b9d3776944c05dcc9967114c2263b932daa4d7057ee24fb338a1915145558e3.
- O histórico mostra a publicação inicial do arquivo em 48c8238 (mensagem chore(ci): publish existing workflow [skip ci]) e atualização posterior em 3268d28 (ci: detect stale generated architecture atlas). O blob presente no remoto agora é idêntico ao local.
- O workflow define checkout, instalação de Rust 1.100.1 e comandos de fmt, teste da ferramenta de governança, check/diff/atlas e verificação de diff do atlas. Isso descreve o arquivo versionado, não um resultado atual de execução do GitHub Actions.

## Correção do baseline

A nota inicial de 11/12 registrava corretamente que o primeiro envio do workflow foi rejeitado por falta de escopo. A afirmação de que o branch público ainda ficaria sem o arquivo tornou-se histórica: a publicação foi concluída depois. O baseline deve manter a causa inicial como histórico e apontar P338 como rechecagem atual.

## Estado

A identidade local/remota do workflow foi confirmada por blob e pelo branch remoto. Nenhuma edição de workflow, disparo de Actions, consulta de status de job, build, teste, dependência ou arquitetura ocorreu. O Gate A00 e a bancada P35 não são afetados.
