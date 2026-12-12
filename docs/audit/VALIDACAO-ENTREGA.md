# Validação da entrega v0.9

Verificados: 9 snapshots, 8 históricos byte a byte, IDs e arestas válidos, diff (audit adicionado; governance alterado), JSON do atlas igual aos snapshots, SVG XML válido, 19 entradas, 63 páginas e texto histórico preservado. Verificação estrutural externa, não teste do runtime. Cargo ausente: testes Rust não executados. Não houve auditoria de código upstream, benchmarks, builds da rede ou teste de segurança real.

## Atualização de CI — 12/12/2026

O workflow público [#139](https://github.com/Coding-BR/ideal-mesh/actions/runs/49011714190), no commit `d326cf4`, concluiu `validate` com sucesso. O arquivo de workflow desse commit executa formatação, testes bloqueados do workspace, validação/diff dos snapshots e geração do atlas com Rust 1.100.1. Essa evidência posterior não altera o escopo da verificação estrutural acima e não valida código upstream ou runtime de rede. Os logs detalhados requerem autenticação GitHub; o escopo e os comandos foram lidos no workflow versionado.
