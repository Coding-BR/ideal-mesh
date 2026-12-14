# Registro de mudança — revisão da reversão de timeout no FIPS `master` (P362)

- **Data:** 14/12/2026.
- **Objetivo:** explicar estaticamente a reversão do timeout pós-rekey registrada em P360.
- **Fontes:** commit upstream `b3f89101f18eb8beeb3b25706df83231d5b9df72`, patch revertido `30575d7` e código do sweep/estado de sessão no mesmo SHA.
- **Resultado:** o head usa apenas a última atividade de dados de aplicação no sweep e remove o instante de rekey. O mantenedor justifica a reversão pela divergência de sessão entre peers de versões diferentes. O efeito foi classificado como rationale upstream, sem reprodução independente.
- **Arquivos afetados:** relatório P362, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e ficha FIPS.
- **Verificação:** leitura estática dos commits e arquivos no SHA fixado e `git diff --check`; nenhum build, teste ou execução candidato.
- **Arquitetura:** sem mudança; snapshots, notas e seleção inalterados.
- **Limites:** FIPS `master` permanece separado do pin `v0.5.3`; cobertura restante e comportamento em runtime não reavaliados; P35 e Gate A00 pendentes.
