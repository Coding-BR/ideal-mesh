# A00 P487 — vida útil do resultado do worker FMP

- **Objetivo** — delimitar um caso de reutilização de índice entre a autenticação no worker e o consumo do resultado pelo RX.
- **Escopo** — leitura estática do pin FIPS e ensaio Rust sintético para a sequência de troca de sessão. Sem alteração ou execução do candidato.
- **Riscos** — a hipótese exige reutilização do índice para o mesmo peer e atraso do evento. A frequência e o efeito em execução não foram medidos.
- **Interfaces** — adaptador de teste para enfileirar um resultado autenticado, trocar sessões e observar efeitos no consumo.
- **Aceite** — distinguir sessão atual, anterior em drain e encerrada. Detectar um modelo que compara somente o índice e outro que descarta tudo.
- **Reversão** — remover o ensaio e os documentos associados. O código do candidato permanece intacto.
- **Arquitetura** — sem mudança de arquitetura. P35 e A00 continuam pendentes.
- **Verificação local** — formatação, Clippy estrito e suíte Linux passaram. Os controles sintéticos detectaram comparação apenas por índice e descarte indiscriminado. A hipótese não foi executada no FIPS.
