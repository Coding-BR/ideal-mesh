# Registro de mudança — cobertura de counter alto no release FIPS (P380)

- **Data:** 14/12/2026.
- **Objetivo:** complementar a comparação de testes da P379 com o pin release FIPS v0.5.3.
- **Escopo:** testes Noise, FMP decrypt forged, rekey parity e sessão/drain; refinamento do P292-FIP-04.
- **Resultado:** v0.5.3 testa 25 frames com header counter a partir de 1.000.001 e ciphertext aleatório que falha AEAD, inclusive antes de um heartbeat genuíno; isso cobre counter alto não autenticado. Também existem testes unitários de salto da janela e testes separados de cutover/restart. A sequência integrada AEAD válida com counter alto → rekey/drain → frame de counter baixo na sessão nova não foi localizada nos arquivos revisados.
- **Limites:** busca estática dirigida a decrypt_forged, decrypt_failure, rekey_parity, session e Noise tests; não é afirmação de cobertura exaustiva de todos os comportamentos nem resultado runtime. Nenhum teste, build ou candidato executado.
- **Interfaces afetadas:** documentação A00/P292 apenas. Sem mudança de código, dependência, SPEC, ADR, snapshot, notas ou seleção.
- **Aceite:** registro de cobertura documental; a lacuna autenticada permanece como critério futuro de validação.
