# A00 P463 — revisão de recibos de rodada offline

O [adendo P471](A00-P471-P35-CASE-COVERAGE-2026-12-15.md) descreve o schema 2 com associação de casos P292 às etapas. O schema 1 mantém cobertura de casos `not_assessed`.

O comando abaixo lê uma pasta privada de evidências. Ele não executa comandos do plano nem verifica por si só a identidade do operador. Obtenha o SHA-256 de `plan.json` por um canal independente e confiável.

```text
mesh-lab-observe run-review DIRETORIO PLAN_SHA256
```

O código 0 indica consistência dos arquivos apresentados, inclusive quando a rodada relatada falhou ou ficou incompleta. O campo `reported_execution_status` distingue `passed`, `failed`, `incomplete` e `inconsistent`. Código 2 indica divergência do plano ou das evidências. Código 1 indica entrada inválida ou falha de leitura. A saída mantém `lab_acceptance=not_assessed` e exige revisão independente.

## Arquivos

Todos os arquivos ficam diretamente no diretório privado. Use nomes simples, sem links. Os arquivos grandes de log e artefatos são lidos em fluxo. O plano, recibo e relatórios JSON têm limite de 16 MiB.

| Arquivo | Conteúdo |
|---|---|
| `plan.json` | Plano previamente revisado e fixado por SHA-256. |
| `preflight.json` | Saída completa de `bundle preflight` com perfil correspondente e `matches=true`. |
| `lab-review.json` | Saída de `dedicated-review` com evidência consistente. O aceite humano de P35 permanece separado. |
| `authorization.txt` | Registro privado da autorização específica e do aceite humano aplicável. Seu hash vincula o registro ao plano. |
| `receipt.json` | Relato da rodada, com comandos, códigos de saída, logs e artefatos. |
| `checkout-diff.json` | Diferenças observadas no checkout descartável, inclusive `Cargo.lock`. |
| Logs e artefatos | Arquivos regulares referidos no recibo por nome, tamanho em bytes e SHA-256. |

O plano usa `schema=1`, `kind=p35-run-plan` e contém os campos `profile` com `candidate`, `commit`, `target` e `toolchain`, os hashes `preflight_sha256`, `lab_review_sha256`, `authorization_sha256`, o objeto `environment`, o objeto `tools`, a lista `steps`, a lista `artifacts` e `allowed_checkout_changes`. O perfil deve coincidir com o da pré-verificação. O ambiente inclui `CARGO_NET_OFFLINE` com valor textual `true`. Registre versões e hashes de `rustc`, `cargo` e das ferramentas nativas usadas. Nunca inclua credenciais.

Cada ferramenta é um objeto com `version` e `sha256`, indexado pelo nome. Cada etapa contém `id` e `argv`, uma lista de argumentos na ordem original. `artifacts` contém nomes de arquivos esperados. `allowed_checkout_changes` contém caminhos relativos exatos previamente revisados, ou uma lista vazia quando nenhuma alteração é permitida.

O recibo usa `schema=1`, `kind=p35-run-receipt` e contém `plan_sha256`, `profile`, `environment`, `tools`, `started_at_unix_seconds`, `finished_at_unix_seconds`, `checkout_diff_sha256`, `steps` e `artifacts`. Os campos de perfil, ferramentas e ambiente devem coincidir com o plano. Cada etapa repete `id` e `argv`, adicionando `exit_code` e `log` com `file`, `size` e `sha256`. Cada artefato usa os mesmos três campos de `log`. Uma rodada interrompida pode registrar um prefixo das etapas e os artefatos efetivamente produzidos.

O arquivo de diferenças usa `schema=1`, `kind=p35-checkout-diff` e `changes`, uma lista de objetos com `path` relativo e `status` igual a `added`, `modified` ou `deleted`. Registre a comparação antes/depois em evidência privada para revisão independente.

## Limites da revisão

O [coletor P485](../../tools/mesh-lab-observe/README.md#revisão-de-recibo-de-rodada) gera o comparativo a partir de snapshots locais. Preserve os snapshots fora do checkout e confira sua origem e seus horários de coleta de forma independente.

O verificador confere os hashes dos arquivos apresentados e a correspondência dos registros. O relatório de diferenças e as identidades das ferramentas são declarações do operador. O revisor precisa confirmar a origem do plano, o aceite de P35, a autorização, os binários realmente usados, a execução, a política de rede e a comparação do checkout. O verificador não autentica assinaturas, não observa processos e não aprova candidatos. Ele não substitui a verificação da mídia nem a revisão de segurança e licença.

[Plano de laboratório P461](A00-P461-DEDICATED-LAB-PLAN-2026-12-15.md) · [Pré-verificação P455](A00-P455-P35-PREFLIGHT-RESULTS-2026-12-15.md).
