# Registro A00 P434 — teste Linux com namespaces sintéticos

Data: 15/12/2026.

- **Objetivo:** verificar P431–P433 juntos em uma topologia Linux real e descartável, incluindo comunicação, controles positivos e rejeição de rotas indevidas.
- **Escopo:** teste de integração Rust opt-in em runner Linux hospedado do GitHub. Cria quatro namespaces e pares veth exclusivos dentro do runner, com endereços sintéticos. Os executáveis de teste rodam sem privilégios.
- **Riscos:** a criação de namespaces requer `sudo` no runner. O teste limita as alterações a nomes exclusivos e remove os namespaces criados ao terminar. Não executar em host de usuário ou runner compartilhado.
- **Interfaces:** teste ignorado por padrão, etapa específica de CI e registro de testes do recibo G0.
- **Aceite:** observações válidas nos dois peers, comunicação bidirecional, controles positivos independentes, negação sem rota, rejeição de rota padrão e regra customizada, revisão offline consistente.
- **Arquitetura:** sem mudança do protocolo ou snapshots. Esta topologia sintética não é a bancada Hyper-V P35 e não executa candidatos.

## Verificação

Formatação e 25 testes regulares passaram localmente com Rust 1.98.1 GNU LLVM e `rust-lld`. O teste privilegiado permanece ignorado na execução comum e é acionado explicitamente na CI hospedada. Seu resultado integra o relatório de testes do recibo G0.

O teste cria pares `veth` apenas nos namespaces exclusivos, executa os binários sem privilégios e remove os namespaces ao encerrar. A revisão recebe dados sintéticos, incluindo um arquivo de host que identifica expressamente a ausência de evidência Hyper-V. Para reverter, reverter o commit P434.
