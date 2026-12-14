# Registro de mudança — pin do Nextest para P35 (P316)

- **Data:** 14/12/2026.
- **Objetivo:** verificar se os workflows de teste fixam o runner Nextest que P35 precisa reproduzir offline.
- **Escopo:** CI e `.config/nextest.toml` dos commits FIPS `f4a5b4a...` e Freenet `725d894a...`; documentação P292/P35/Etapa-00.
- **Resultado:** as actions não declaram versão/hash do binário; FIPS fixa a action por SHA, Freenet usa tag `v2`. Configs alteram retry/timeout/grupos. P35 deve preposicionar ferramenta e registrar binary/config hashes e filtros; não se conhece a versão efetiva em runs históricos.
- **Arquitetura e snapshots:** sem mudança de arquitetura, requisito, dependência, ADR, seleção ou snapshot.
- **Verificações:** leitura estática dos workflows/configs fixados e `git diff --check`; nenhum comando de instalação, teste, build, script ou runtime.
- **Limites:** não foi escolhida uma versão de Nextest nem comprovada equivalência com runner CI; host/cache P35 e Gate A00 permanecem pendentes.
