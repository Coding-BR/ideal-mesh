# A00 P295 — cobertura estática da CLI de análise

Data: 14/12/2026. **Inventário de testes no source e no workflow; nenhum teste foi executado ou criado nesta revisão.** Não é conclusão de vulnerabilidade. Gate A00 permanece PENDENTE.

## Objetivo e método

Delimitar o que a validação G0 da ferramenta `mesh-architecture` cobre em relação aos subcomandos adicionados para SBOM e proveniência upstream. Leitura do workspace Rust, atributos `#[cfg(test)]`/`#[test]`, workflow versionado e registros P233/P234. O inventário é estático e não substitui resultado atual de CI.

## Cobertura encontrada

Há seis casos `#[test]` em `tools/mesh-architecture/src/main.rs`: `history`, `changes`, `audit_gate`, `dangling`, `false_status` e `duplicate`. Eles carregam snapshots, verificam diferenças de versões e recusam aresta pendente, status sem evidência e ID duplicado. A busca no crate não encontrou módulos de teste em `sbom.rs`, `dependency_atlas.rs`, `source_pins.rs` ou `source_compare.rs`.

O workflow `.github/workflows/architecture.yml` inclui `cargo test --locked --workspace`, `mesh-architecture check`, `diff 0.8 0.9`, `atlas` e diff do HTML gerado. Não chama `sbom cargo`, `atlas cargo`, `cargo-svg`, `cargo-evidence`, `cargo-sourcepins` ou `cargo-sourcecompare`. Assim, o workflow protege snapshots e atlas, mas não dá cobertura de regressão às ferramentas de reconciliação de dependências/fontes.

Os relatórios [P233](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md) e [P234](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md) registram execuções históricas reais de comparação. Esses resultados documentam os conjuntos específicos processados; não cobrem automaticamente erros de entrada, archives hostis, falhas parciais ou a política offline do P294.

## Matriz de lacunas e evidência necessária

| Superfície | Cobertura automatizada observada | Evidência que falta para uma regressão confiável |
|---|---|---|
| Parser de argumentos/report ID/limite/PURL e caminhos de entrada/saída | Nenhum caso no crate identificado. | Entradas válidas e inválidas; rejeitar opção duplicada/incompatível sem iniciar subprocesso nem criar arquivo. |
| Política de execução Git | Nenhum caso no crate identificado. | Configuração efetiva nega protocolos fora da política, credenciais, prompt e hooks; fetch fica observável por uma interface testável. |
| Política Cargo online/offline | Nenhum caso no crate identificado. | O modo escolhido tem que ser explícito; perfil P35 falha fechado e não efetua egress. Hoje `source_compare.rs` fixa `CARGO_NET_OFFLINE=false`. |
| Archive e parser de `tar` | Nenhum caso no crate identificado. | Arquivo absoluto, `..`, separador Windows, link simbólico/hardlink/tipo especial, membro duplicado, tamanho comprimido/expandido no limite e acima dele. |
| Extração temporária | Nenhum caso no crate identificado. | Contenção canônica, rejeição de symlink/escape, limpeza após sucesso/erro e prova de que uma pasta fora do prefixo/`temp_dir` nunca é removida. |
| Reprodutibilidade de saídas | Nenhum caso no crate identificado. | Hashes/ordenação estáveis, diretório de saída previsto e arquivo existente não sobrescrito fora do destino declarado. |
| Erros de subprocessos | Nenhum caso no crate identificado. | Código de saída, stderr limitado/redigido, cancelamento/timeout e limpeza após falha em cada etapa. |

Essa tabela é uma lacuna de cobertura do utilitário próprio, não evidência de exploração ou defeito em qualquer candidato. As verificações de caminho/limites e isolamento identificadas por leitura P294 ainda são somente guards no source.

## Relação com os gates

G0 da ferramenta tem registros históricos de execução em CI e a workflow atual mantém passos de snapshots/atlas. A cobertura encontrada para o crate sustenta esse escopo estreito; não demonstra segurança das novas rotinas de SBOM, pinagem e comparação. Os comandos P233/P234 já produziram evidências de corpus, porém não equivalem a uma suíte de regressão isolada. O A00 dos candidatos permanece separado e pendente.

Os comandos de comparação não devem ser executados sob P35 até que a lacuna de egress do P294 seja resolvida. Uma futura alteração da ferramenta deve vir acompanhada de testes determinísticos para parser, arquivos/temporários e fronteiras de subprocesso; casos de rede precisam de transporte injetável/mocks ou bancada de rede explicitamente aprovada. Nenhum teste foi proposto como já existente ou passou nesta rodada.

## Resultado e limites

O estado atual concentra os seis testes em snapshots e não tem teste unitário encontrado para as rotinas da CLI que manipulam archives e chamam subprocessos. CI histórica G0 não deve ser generalizada para esses caminhos, e execuções históricas de P233/P234 não cobrem os casos negativos enumerados. Sem alteração de código, lockfile, workflow, snapshots, score ou arquitetura. Nenhum build, teste, script, fetch ou extração foi executado.

## Referências

- [Workflow](../../.github/workflows/architecture.yml), [testes de snapshots](../../tools/mesh-architecture/src/main.rs#L229-L283).
- [SBOM](../../tools/mesh-architecture/src/sbom.rs), [atlas](../../tools/mesh-architecture/src/dependency_atlas.rs), [pins](../../tools/mesh-architecture/src/dependency_atlas/source_pins.rs), [source compare](../../tools/mesh-architecture/src/dependency_atlas/source_compare.rs).
- [P294 — efeitos da CLI](A00-P294-G0-CLI-SIDE-EFFECTS-AND-RUN-PREREQUISITES-2026-12-14.md), [P233 — comparação de fontes](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md), [P234 — submódulos](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md).
