# Registro de mudança — rebaseline ARM32 no FIPS `master` (P374)

- **Data:** 14/12/2026.
- **Objetivo:** distinguir a replay window do release/`maint` da refatoração atual do `master` e verificar se a cobertura recente fecha ARM32.
- **Escopo:** relatório P374, adendo P292 e resumos/índices A00.
- **Resultado:** refs observados permanecem `v0.5.3` e `maint` com janela 2048 e `master` `b3f8910` com janela 8192; os três narrowing permanecem no `master`. Os testes atuais cobrem limites normais/guardas, mas não o alias `2^32`; o job armv7 da CI só executa Clippy da biblioteca.
- **Arquivos afetados:** relatório P374, este registro, plano P292, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e FICHA-FIPS.
- **Verificação:** leitura estática de `crates/fips-core/src/noise/replay.rs`, `cipher.rs`, testes Noise e `.github/workflows/ci.yml` no SHA `b3f89101f18eb8beeb3b25706df83231d5b9df72`; comparação com o SHA `968dc97b8db3041aaba8d63eb764fe5c4941882a` e pin release. Nenhum teste, build, emulação, script ou candidato executado.
- **Arquitetura:** sem mudança; ADRs, snapshots, requisitos, dependências, interfaces, notas e seleção inalterados.
- **Limites:** branch móvel pode avançar; buscas foram limitadas aos caminhos citados. P35 e Gate A00 seguem pendentes; nenhuma correção foi validada.
