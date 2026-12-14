# A00 P333 — rechecagem da origem de `rustc-demangle/std`

Data: 14/12/2026. **Consulta de árvore Cargo inversa e leitura estática de manifests; sem build, teste, Nextest ou runtime.**

## Pergunta, escopo e critério

P329 deixou `wasmtime-environ/std → rustc-demangle?/std` como candidato para o feature extra metadata `rustc-demangle@0.1.27/std`. P333 verifica se `wasmtime-environ` ativa a dependência opcional no perfil selecionado. O critério é demonstrar a ativação do caminho opcional (`demangle`) e uma aresta selecionada até `rustc-demangle`; uma referência fraca no manifest não basta.

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Cargo:** `1.95.0`, imagem `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Perfil:** tree `--target all`, mesmos flags P326/P331; SHA-256 `99A6A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4`. Features metadata referenciadas abaixo vêm do crosswalk P329/P331.
- **Isolamento:** consulta Cargo offline/locked; checkout e cache somente para leitura; container sem rede e raiz somente leitura.

## Evidência

1. P329/P331 registram no metadata `rustc-demangle@0.1.27` com `std`; o nó `wasmtime-environ@48.0.11` tem `std`, mas não `demangle`.
2. No manifest pinado, `wasmtime-environ/demangle` habilita `dep:rustc-demangle`; `wasmtime-environ/std` contém `rustc-demangle?/std`. A dependência é opcional. A busca nos manifests do checkout e do cache registry consultado encontra essa referência fraca somente em `wasmtime-environ`; nenhum outro manifest pede `rustc-demangle/std` diretamente.
3. A árvore inversa `cargo tree --offline --locked --target all -i rustc-demangle@0.1.27` mostra somente `backtrace@0.3.76` como caminho selecionado. `wasmtime-environ` não aparece; o nó tree de `rustc-demangle` não tem features. Logo, o caminho selecionado não ativa `std` por `wasmtime-environ`.
4. Cargo documenta que `?/` só habilita uma feature da dependência opcional quando algo já habilitou essa dependência. O nó `wasmtime-environ` não tem a feature `demangle`, e a árvore não contém a aresta opcional desse pacote. [Cargo Book — features](https://doc.rust-lang.org/cargo/reference/features.html).

## Conclusão e limite

`wasmtime-environ/std → rustc-demangle?/std` não é uma origem ativa demonstrada no tree selecionado: `demangle` não está habilitada e `wasmtime-environ` não chega a `rustc-demangle` pela árvore inversa. Metadata ainda registra `rustc-demangle/std`; sua proveniência continua aberta. P333 não atribui esse extra a outro pacote e não classifica a diferença como bug do Cargo.

Próximo passo: alinhar a seleção de workspace/plataforma do metadata com os roots e exclusões do tree e examinar a proveniência restante sem inferi-la de arestas opcionais listadas.

## Estado

Foi consultada a árvore inversa Cargo e lidos manifests/checksums pinados. Nenhum build, teste, Nextest, runtime, código ou dependência foi alterado. Snapshot, ADR e arquitetura permanecem sem mudança; P35 e Gate A00 seguem pendentes.
