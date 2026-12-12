# A00 P164 — privacidade do relatório de diagnóstico Freenet

- **Data:** 12/12/2026
- **Objetivo e escopo:** revisar em `v0.2.177` o conteúdo, consentimento, sanitização e transporte do comando `freenet service report`.
- **Mudanças:** criado relatório P164; ficha registra que o resumo de consentimento omite que a resposta inclui todos os contratos hospedados, IDs de peers conectados, IDs locais de inscrição e contagens.
- **Efeito e limites:** upload do fluxo normal requer confirmação ou `--yes`; não foi demonstrado envio automático. O payload contém metadados sensíveis e a rota de consentimento pode ser mais precisa. Um destino customizado pode usar HTTP; retenção/controle do servidor não foram verificados.
- **Verificação:** leitura estática do commit `725d894a545d5c80abed12f53253413d800f336f` e do `freenet-stdlib 0.12.2` no lockfile; testes-fonte lidos, não executados.
- **Decisão:** sem CVSS, nota N/D, sem adoção; gate A00 pendente.
- **Arquitetura e snapshots:** sem mudança.
