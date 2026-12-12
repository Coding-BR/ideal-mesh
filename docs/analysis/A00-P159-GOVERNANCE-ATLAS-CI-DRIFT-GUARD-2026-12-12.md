# A00 P159 — CI não detectava divergência do atlas gerado

Data: 12/12/2026.

## Objetivo e escopo

Determinar se o workflow de arquitetura falha quando `architecture/atlas.html` diverge do que os snapshots e o template versionados geram. Escopo: run público #139 no commit `d326cf4`, `.github/workflows/architecture.yml` e implementação local de `mesh-architecture atlas`. Leitura estática; nenhum teste/build local foi iniciado.

## Evidências

- O run público [#139](https://github.com/Coding-BR/ideal-mesh/actions/runs/49011714190) terminou com status `Success` no commit `d326cf4`.
- Nesse commit, o workflow termina com `cargo run --locked -p mesh-architecture -- atlas`; não há passo comparando o arquivo gerado com o HTML versionado.
- A implementação `atlas` carrega e valida os snapshots, verifica que o template contém exatamente um marcador `__DATA__` e grava `architecture/atlas.html`. Ela não compara o resultado com o arquivo anterior nem falha por diferença.
- Assim, a execução #139 comprova que a geração terminou, mas não que a cópia rastreada no Git já correspondia ao resultado gerado. Não foi constatada divergência real; a conclusão é sobre ausência de um gate de sincronização.

## Alteração

Foi acrescentado após a geração o passo `git diff --exit-code -- architecture/atlas.html`. Com isso, se gerar o atlas modificar o arquivo versionado no checkout do CI, o job deve falhar e expor o diff. O passo não altera o atlas nem os snapshots.

## Critérios de aceite e validação

- **Aceite:** CI deve gerar o atlas e concluir sem diff, falhando caso o artefato esteja desatualizado.
- **Validação desta alteração:** GitHub Actions run `49012670686` no commit `3268d28fabc6275745cefc3d32924e559bef980d` terminou com sucesso. O job `validate` reporta sucesso para todos os passos, inclusive a geração do atlas e o novo `git diff --exit-code -- architecture/atlas.html`. Nenhum teste/build foi executado localmente.
- **Risco/limite:** o gate compara somente esse HTML gerado. Não valida a correção semântica dos próprios snapshots, o SVG, o conteúdo da arquitetura frente ao código, nem o runtime dos candidatos.

## Resultado e estado

Antes de P159, CI deixava passar possível deriva entre fonte e `atlas.html`. A proteção foi adicionada e o run `49012670686` concluiu sem diff, então o HTML versionado coincidiu com o que o gerador produziu nesse commit. Nenhuma divergência foi constatada; nenhuma mudança de arquitetura, snapshot ou pontuação. A00 continua PENDENTE e a matriz N/D.

## Fontes

- [Workflow antes da correção no commit `d326cf4`](https://github.com/Coding-BR/ideal-mesh/blob/d326cf4/.github/workflows/architecture.yml)
- [Run #139](https://github.com/Coding-BR/ideal-mesh/actions/runs/49011714190)
- [Run de validação do guard no commit `3268d28`](https://github.com/Coding-BR/ideal-mesh/actions/runs/49012670686)
- [`mesh-architecture` — gerador `atlas`](../../tools/mesh-architecture/src/main.rs)
- [P159 workflow corrigido neste repositório](../../.github/workflows/architecture.yml)
