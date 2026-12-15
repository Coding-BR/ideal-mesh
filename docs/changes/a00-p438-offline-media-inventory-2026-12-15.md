# Registro A00 P438 — inventário de mídia offline

Data: 15/12/2026.

- **Objetivo:** verificar a integridade dos arquivos de mídia preparados para P35/P427 antes de usá-los em bancada.
- **Escopo:** inventário e comparação offline de uma árvore de arquivos regulares, com perfil declarado e hashes SHA-256. A ferramenta não baixa, extrai ou executa fontes.
- **Riscos:** um inventário criado de entradas adulteradas preserva a adulteração. A origem dos arquivos, a assinatura da mídia e o vínculo real com o commit precisam de verificação independente. A árvore deve permanecer estável durante a leitura.
- **Interfaces:** comandos locais `bundle inventory` e `bundle verify` no observador P35. Nenhuma dependência de produção ou configuração de rede muda.
- **Aceite:** detectar arquivos ausentes, extras e alterados, perfil divergente, caminhos inválidos e links simbólicos. Incluir testes positivos e negativos.
- **Arquitetura:** sem mudança de arquitetura ou snapshots do protocolo. O contrato do inventário é registrado no ADR-0007. P35 segue sem aceite.

## Verificação local

Formatação e 32 testes passaram com Rust 1.98.1 GNU LLVM no Windows, incluindo a CLI com mídia sintética alterada. A tentativa de Clippy local não foi concluída por falta do componente GNU LLVM e das bibliotecas do SDK MSVC na alternativa instalada. A CI Linux também executa o teste de links simbólicos.

Nenhuma mídia real foi preparada ou certificada. Para reverter, reverter o commit P438.
