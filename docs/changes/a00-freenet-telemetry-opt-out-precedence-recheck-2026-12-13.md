# Registro de mudança — precedência do opt-out de telemetria do Freenet

- **Data:** 13/12/2026
- **Etapa:** A00, recheck de privacidade e configuração.
- **Objetivo e escopo:** verificar se o resultado P95 de `v0.2.176` continua aplicável ao release Freenet `v0.2.177` e ao `main` fixado em P252, incluindo o modo `local`.
- **Resultado:** PR #6785 é ancestral do release e do `main`; CLI/env explícito precede o valor salvo naquela execução, o default da telemetria continua `true` e o opt-out salvo não é apagado por override para `true`. Para `freenet local`, config compartilhado `false` é reaplicado sem override explícito. P95 fica limitado a `v0.2.176`; P99/P100 e P179 continuam questões separadas.
- **Arquivos atualizados:** relatório P262, ficha Freenet, P95, `README.md`, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e este registro.
- **Verificação:** refs via `git ls-remote`, relação de ancestralidade via GitHub API, leitura estática de `config.rs` e `bin/freenet.rs` nos dois SHAs, PR #6785 e `git diff --check`. Nenhum teste, build ou script foi executado.
- **Arquitetura e snapshots:** sem mudança; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
- **Limite:** não houve validação dinâmica do comportamento nem confirmação independente dos resultados de teste descritos no PR. Gate A00 continua PENDENTE.
