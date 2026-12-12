# Validação da entrega v0.9

Verificados: 9 snapshots, 8 históricos byte a byte, IDs e arestas válidos, diff (audit adicionado; governance alterado), JSON do atlas igual aos snapshots, SVG XML válido, 19 entradas, 63 páginas e texto histórico preservado. Verificação estrutural externa, não teste do runtime. Cargo ausente: testes Rust não executados. Não houve auditoria de código upstream, benchmarks, builds da rede ou teste de segurança real.

## Atualização de CI — 12/12/2026

O workflow público [#139](https://github.com/Coding-BR/ideal-mesh/actions/runs/49011714190), no commit `d326cf4`, concluiu `validate` com sucesso. O arquivo de workflow desse commit executava formatação, testes bloqueados do workspace, validação/diff dos snapshots e geração do atlas com Rust 1.100.1, mas não comparava o HTML gerado ao arquivo versionado. O follow-up P159 adicionou essa comparação; o run [49012670686](https://github.com/Coding-BR/ideal-mesh/actions/runs/49012670686), no commit `3268d28`, também concluiu com sucesso incluindo o guard. Essa evidência posterior não altera o escopo da verificação estrutural acima e não valida código upstream ou runtime de rede.
