# Registro G0 P430 — verificação de recibos distribuídos

Data: 15/12/2026.

- **Objetivo:** permitir conferir um recibo P429 após baixar seus arquivos, contra os bytes dos artefatos e o commit Git indicado.
- **Escopo:** comando Rust de verificação, testes e CI G0. Não executar candidatos A00.
- **Riscos:** um recibo sem assinatura pode ser substituído junto com os arquivos. A verificação confirma consistência dos hashes, sem comprovar autoria ou execução de testes.
- **Interfaces:** CLI `receipt verify`, workflow de arquitetura e documentação de uso.
- **Aceite:** conferir commit, fonte, snapshot, relatório e todos os artefatos; rejeitar entradas ausentes, divergentes ou duplicadas; testar um relatório adulterado na CI.
- **Arquitetura:** sem mudança de arquitetura, snapshots, dependências Rust ou fronteiras de confiança.

## Verificação local

Dez testes passaram com Rust 1.98.1 GNU LLVM e `rust-lld`. O verificador aceitou o recibo P429 e os arquivos locais correspondentes e rejeitou uma cópia alterada do relatório. A CI repete os casos positivo e negativo com a toolchain fixada. O comando requer o objeto Git do commit no clone e confere consistência de conteúdo. A assinatura continua fora deste escopo.

Para reverter, reverter o commit P430. A geração de recibos P429 permanece disponível.
