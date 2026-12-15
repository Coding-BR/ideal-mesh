# Registro A00 P433 — revisão das evidências P35

Data: 15/12/2026.

- **Objetivo:** conferir a consistência dos relatórios P431/P432 e identificar lacunas antes da revisão humana da bancada proposta em P427.
- **Escopo:** comando Rust offline que lê um manifesto local, duas observações de guest, sondas declaradas e evidência do host. Calcula hashes dos arquivos e verifica cobertura dos dois sentidos entre peers e dos controles para host e destino externo.
- **Riscos:** arquivos e rótulos podem ser falsificados. A evidência do host é anexada por hash e requer revisão independente. Resultados de timeout, rota ou permissão precisam de controle positivo e análise do ambiente. Relógios e identidade dos guests não são autenticados.
- **Interfaces:** `mesh-lab-observe review MANIFEST`, documentação e testes sintéticos. O comando não executa sondas, não altera a rede e nunca aceita P35 automaticamente.
- **Aceite:** detectar relatórios ausentes, rótulos incompatíveis, cobertura incompleta e resultados inconclusivos; conservar hashes e intervalo observado para revisão. Nenhum endereço é incluído na saída.
- **Arquitetura:** sem mudança de arquitetura do protocolo ou snapshots. `sha2` já estava no workspace e passa a ser usado diretamente pelo observador. P35 permanece pendente de autorização e revisão.

## Verificação local

Vinte e cinco testes passaram com Rust 1.98.1 GNU LLVM e `rust-lld`. A revisão foi exercitada com evidências sintéticas completas, ausentes, divergentes e caminhos inválidos. A CLI retornou código `2` para o manifesto sem evidências. A formatação passou. Nenhuma bancada ou candidato foi executado.

Para reverter, reverter o commit P433. A coleta P431 e a sonda P432 permanecem disponíveis.
