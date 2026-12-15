# Registro G0 P429 — recibo do build de governança

Data: 15/12/2026.

- **Objetivo:** gerar em CI um recibo que associe o commit efetivo, a fonte versionada, o snapshot, a ferramenta, o alvo, o relatório de testes e os artefatos.
- **Escopo:** novo comando Rust de recibo de build e workflow G0. O comando `receipt` existente permanece disponível.
- **Riscos:** o recibo é local e não assinado. O hash do relatório identifica os bytes fornecidos e não comprova sozinho a execução de testes. O alvo é informado pelo operador. O CI deve produzir os arquivos no mesmo job e conferir os hashes.
- **Interfaces:** CLI `receipt build`, artefato do GitHub Actions e workflow `Architecture documentation`.
- **Critérios de aceite:** gerar recibo com hashes verificáveis, rejeitar entradas ausentes ou ambíguas, testar a implementação e conferir o recibo no CI contra os arquivos produzidos.
- **Arquitetura:** sem mudança de arquitetura, schema dos snapshots, dependências Rust ou fronteiras de confiança. Nenhum candidato A00 é executado.

## Verificação local

Formatação, build e nove testes passaram com Rust 1.98.1 GNU LLVM e `rust-lld` já instalados. O alvo Windows MSVC padrão não encontrou `link.exe`. A CI executa o build Linux com a toolchain fixada, confere os hashes e guarda o recibo junto aos arquivos. O recibo de build permanece sem assinatura e não serve como atestação de release.

Para reverter, reverter o commit P429. O comando `receipt` anterior permanece disponível.
