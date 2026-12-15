# A00 P467 — atualização de triagem OSV dos perfis nativos

- **Objetivo** — consultar advisories atuais dos pacotes crates.io presentes nos SBOMs Linux P217/P218 dos pins P292.
- **Escopo** — consultas públicas por nome e versão de dependências normal/build. Nenhum código candidato será compilado ou executado.
- **Riscos** — correspondências podem ter aliases e condições de exploração específicas. Os SBOMs não cobrem dev, todos os alvos ou o binário final.
- **Interfaces** — relatório e dados de triagem com hashes dos SBOMs de entrada. Nenhuma alteração de dependências ou de arquitetura.
- **Aceite** — conferir a correspondência e completude das respostas por lote, registrar IDs e datas de modificação e distinguir os perfis.
- **Reversão** — remover os novos dados e referências documentais.

## Verificação

O OSV respondeu aos 650 pares únicos em lotes completos. Foram obtidos 42 registros únicos e conferidas as datas de modificação. Os hashes dos três SBOMs e os caminhos de cada correspondência foram verificados no grafo. A [triagem](../analysis/A00-P467-NATIVE-PROFILE-OSV-TRIAGE-2026-12-15.md) separa condições de exposição e pendências. Nenhum candidato foi compilado ou executado.
