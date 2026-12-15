# Registro A00 P451 — inventário com hash fixado

Data: 15/12/2026.

- **Objetivo:** permitir que o observador confira o hash independente do inventário P438 antes de examinar a mídia.
- **Escopo:** adicionar um modo de verificação com SHA-256 explícito, preservando os comandos existentes.
- **Riscos:** um hash fornecido pela mesma origem comprometida não autentica o inventário. A mídia deve permanecer estável durante a leitura.
- **Interfaces:** CLI e relatório JSON do observador Rust. Sem execução de arquivos da mídia.
- **Aceite:** testar hash correto, divergente e inválido, confirmar rejeição antes da leitura da mídia e preservar os testes existentes.
- **Arquitetura:** sem mudança de arquitetura, dependências ou snapshots.

## Resultado

O comando com hash fixado passou nos testes e conferiu as três mídias preparadas. Um hash divergente interrompe a leitura antes de percorrer a mídia. [Evidência](../analysis/A00-P451-PINNED-MEDIA-INVENTORY-2026-12-15.md).

A autenticidade da referência e o aceite da bancada permanecem externos ao comando.
