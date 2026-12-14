# Registro de mudança — efeitos da CLI de governança (P294)

- **Data:** 14/12/2026.
- **Objetivo:** classificar subcomandos locais por leituras, gravações, subprocessos, rede e condições para execução futura.
- **Escopo/interfaces:** leitura estática de `main.rs`, `sbom.rs`, `dependency_atlas.rs`, `source_pins.rs`, `source_compare.rs`, workflow e P35/G0. Sem código/workflow/snapshot alterado.
- **Risco:** executar `cargo-sourcecompare` sob hipótese incorreta de offline; além do Git HTTPS, Cargo define `CARGO_NET_OFFLINE=false`, e a opção de submodules amplia os destinos. A limpeza recursiva está prefixada/canonicalizada no temporário gerido pelo comando, mas não foi exercitada.
- **Resultado:** separa comandos locais/read-only, geradores de artefato, SBOM offline e comparação de fontes com rede; recomenda adicionar modo local-mirror antes de usar a comparação sob P35. Nenhum subcomando foi executado.
- **Verificação:** leitura de source e configuração; `git status`, `rustup toolchain list` e comparação do HEAD local/remoto. Nenhum build, teste, fetch, clone ou extração nesta rodada.
- **Limites:** revisão estática não prova efeitos dinâmicos de `tar`, Cargo/Git instalados ou tratamento de falha; G0 histórico não é status de CI do HEAD atual. Gate A00 permanece PENDENTE.
