# G0 — validação da ferramenta de governança por CI

Data: 12/12/2026.

## Objetivo e escopo

Atualizar o estado de G0 com a execução pública do workflow de arquitetura no commit `d326cf4` (`docs(audit): recheck rustables 0.9 batch ownership`). A revisão cobre somente a ferramenta local `mesh-architecture`, snapshots e atlas documental; não executa nem valida os candidatos de rede.

## Evidência

- A execução GitHub Actions [#139](https://github.com/Coding-BR/ideal-mesh/actions/runs/49011714190), disparada pelo push de `d326cf4`, aparece como `Success`; a página registra 20 s de duração. O job único `validate` aparece como concluído com sucesso em 17 s. A página do job não expõe logs sem autenticação, então esta confirmação se limita ao status público e ao workflow fixado no próprio commit.
- O workflow `.github/workflows/architecture.yml` fixa a action `checkout` por SHA e instala Rust `1.100.1` com `rustfmt` e `clippy`. Seus passos são `cargo fmt --all -- --check`, `cargo test --locked --workspace`, `cargo run --locked -p mesh-architecture -- check`, `diff 0.8 0.9` e `atlas`.
- A implementação de `atlas` valida que o template contém um único `__DATA__` e então grava `architecture/atlas.html`. No commit `d326cf4`, o workflow não comparava o arquivo gerado com a cópia versionada; portanto o sucesso do run #139 não prova que o HTML commitado estava atualizado. Nenhuma divergência do artefato foi observada nesta leitura.
- `Cargo.lock` e `rust-toolchain.toml` existem no commit observado. A execução bem-sucedida indica que os passos declarados terminaram sem falha nesse runner.

## Resultado e limites

**G0 da ferramenta de governança está validado no runner de CI para o commit `d326cf4`.** Isso acrescenta evidência de formatação, testes do workspace e validação/diff/geração do atlas à preparação anterior.

O resultado não é teste do daemon ou de protocolos de rede: nenhum candidato externo está no workspace Cargo. Não valida comportamento em Windows, macOS, ARM64, hardware real, performance, licenças completas, segurança de upstream ou interoperabilidade. A00 continua PENDENTE, a matriz permanece N/D e ainda não existe decisão de seleção. A revisão original não iniciou execução local: o run #139 foi disparado automaticamente pelo push de `d326cf4`; o run #140 descrito no follow-up P159 também foi disparado pelo push do commit `3268d28`.

P159 registra a lacuna de consistência do atlas e acrescenta ao workflow uma comparação `git diff --exit-code -- architecture/atlas.html` depois da geração. O [run `49012670686`](https://github.com/Coding-BR/ideal-mesh/actions/runs/49012670686), no commit `3268d28fabc6275745cefc3d32924e559bef980d`, terminou com sucesso; o resumo do job marca como `success` tanto `cargo run ... atlas` quanto o novo diff check. Nesse commit, o atlas gerado estava sincronizado com a cópia versionada.

## Arquitetura

Sem mudança de arquitetura ou snapshots; o run #139 validou a estrutura dos snapshots, e o run `49012670686` verificou a sincronização do artefato HTML gerado.

## Fontes

- [Run público #139 no commit `d326cf4`](https://github.com/Coding-BR/ideal-mesh/actions/runs/49011714190)
- [Workflow de arquitetura no commit `d326cf4`](https://github.com/Coding-BR/ideal-mesh/blob/d326cf4/.github/workflows/architecture.yml)
- [G0/A00 — registro inicial](G0-A00-START-2026-12-11.md)
