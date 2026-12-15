# A00 P485 — comparação do checkout descartável

- **Objetivo** — gerar o `checkout-diff.json` P463 a partir de inventários locais antes e depois da rodada.
- **Escopo** — leitura de arquivos regulares, hashes, tamanho e permissões. A coleta ignora apenas metadados `.git`. Não executa comandos do checkout.
- **Riscos** — a coleta requer árvore estável durante cada leitura. A origem e a identidade da máquina continuam sujeitas à revisão independente. Links e arquivos especiais são recusados.
- **Interfaces** — novos comandos `checkout snapshot DIRETORIO` e `checkout diff ANTES DEPOIS`. O comparativo usa o schema 1 existente do P463.
- **Aceite** — detectar adições, alterações e remoções, inclusive de `Cargo.lock`, rejeitar inventários inválidos e testar a saída com `run-review`.
- **Reversão** — remover os comandos e seu módulo. O revisor P463 continua aceitando comparativos fornecidos pelo operador.
- **Arquitetura** — sem mudança de arquitetura. P35 e A00 continuam pendentes.
- **Verificação local** — formatação, Clippy estrito e testes do workspace passaram em Linux. O teste integrado consome o comparativo gerado pelo CLI. A CI também valida a ferramenta no Windows.
