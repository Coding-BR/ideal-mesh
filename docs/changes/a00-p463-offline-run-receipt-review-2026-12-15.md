# Registro A00 P463 — revisão de recibos de rodada offline

- **Objetivo:** conferir a consistência de recibos de builds futuros com um plano fixado por hash, mídia e laboratório revisados.
- **Escopo:** verificador Rust de arquivos locais, sem execução de comandos ou candidatos. Vincula perfil, plano, pré-verificação, relatório P462, registro de autorização, ferramentas, comandos, logs, artefatos e diferenças do checkout.
- **Riscos:** recibos podem ser falsificados. Hashes não autenticam a origem nem provam a execução. A revisão humana deve confirmar autorização, identidade da bancada, ferramentas e resultados. Manter os arquivos privados.
- **Interfaces:** `mesh-lab-observe run-review DIRECTORY PLAN_SHA256`, formato local de plano e recibo. Os comandos existentes permanecem compatíveis.
- **Aceite:** rejeitar plano divergente, arquivos alterados, comandos diferentes e mudanças não previstas. Distinguir consistência de sucesso da execução. Testar casos positivos e negativos com dados sintéticos.
- **Arquitetura:** sem mudança de arquitetura. G1, P408 e aceite P35 continuam pendentes.

## Verificação

Os testes locais passaram com recibos sintéticos, incluindo arquivos alterados, comandos divergentes, diferenças inesperadas, plano adulterado e etapas incompletas. Um teste de integração usa a saída real da pré-verificação de mídia sintética. Nenhum candidato foi executado. A CI verifica os mesmos caminhos em Linux.
