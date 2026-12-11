# Contribuindo

Este repositório está na fase de governança e seleção técnica. A rede Ideal Mesh não está implementada.

## Antes de começar

1. Leia AGENTS.md, README.md, SECURITY.md e docs/SPEC-v0.9.md.
2. Leia ADR-0005 e os arquivos de docs/audit/ antes de tocar em dependências, protocolos ou código de rede.
3. Consulte docs/analysis/BASELINE.md para o estado e as pendências identificadas na preparação.

## Ordem dos gates

- **G0:** validar a ferramenta de governança Rust, registrar resultados reais, fixar toolchain/dependências e versionar Cargo.lock.
- **A00:** auditar candidatos com evidência reproduzível, fichas, matriz, riscos e revisão humana. Nenhum código upstream ou dependência de produção antes da decisão.
- **G1:** protótipo de identidade/transporte somente depois da aprovação de A00. Mantenha compartilhamento, acesso externo, dinheiro e automação desativados por padrão.

Um estado desconhecido deve continuar como N/D ou PENDENTE. Não marque uma capacidade como implementada/verificada sem evidência. Nunca execute scripts externos sem revisão e nunca use chaves ou dados reais em laboratório.

## Cada pull request

- Trate um objetivo por PR e registre escopo, interfaces, critérios de aceite, riscos e reversão.
- Atualize ADR, snapshot, changelog e relatório de mudança quando a arquitetura for afetada; para mudanças sem impacto arquitetural, registre isso explicitamente.
- Liste comandos realmente executados e resultados. Escreva não executado para verificações que não ocorreram.
- Peça revisão humana de segurança/licença antes de aceitar a fundação ou publicar uma release.

Use o modelo em .github/PULL_REQUEST_TEMPLATE.md.
