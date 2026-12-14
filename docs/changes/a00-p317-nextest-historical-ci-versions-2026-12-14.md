# Registro de mudança — versões históricas CI do Nextest (P317)

- **Data:** 14/12/2026.
- **Objetivo:** consultar logs públicos dos pins P292 e registrar versões/hashes concretos do Nextest para o planejamento de cache offline P35.
- **Escopo:** um job CI público por pin FIPS `v0.5.3` e Freenet `v0.2.177`, logs de instalação e metadados dos assets GitHub das releases 0.9.143/0.9.152; atualização P292, P35, ETAPA-00, README e CHANGELOG.
- **Resultado:** o job FIPS consultado usou Nextest 0.9.143; o Freenet, 0.9.152. Os workflows ainda solicitam `latest`, portanto a evidência não fixa execuções futuras. Registrada ressalva para o caminho `--rerun` com portable recordings afetado antes da correção 0.9.150; P292 não usa esse caminho.
- **Interfaces afetadas:** plano de validação e recibo/cache planejado P35; sem mudança de código, dependência, arquitetura, ADR, seleção ou snapshot.
- **Verificações:** revisão dos logs públicos e metadados de releases; `git diff --check`. Nenhum binário foi instalado, nenhum teste/build/script/runtime foi executado.
- **Limites:** hashes são digest de SHA-256 dos assets na API pública do GitHub e a amostra é de um job por projeto; não prova versão de outros runs nem fixa o `latest`. P35, host aceito e Gate A00 permanecem pendentes.
