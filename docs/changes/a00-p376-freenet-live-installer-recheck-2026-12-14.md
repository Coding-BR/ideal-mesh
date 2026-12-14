# Registro de mudança — rechecagem dos instaladores Freenet (P376)

- **Data:** 14/12/2026.
- **Objetivo:** atualizar P286/P287 com hashes e metadados correntes dos instaladores públicos e dos branches source/mirror.
- **Escopo:** relatório P376, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e FICHA-FREENET.
- **Resultado:** Unix continua servido pelo blob antigo `bdc988e`, sem SSHSIG, enquanto `core/main` em `8b10914` tem blob `d550fde` com SSHSIG; o mirror web coincide com o endpoint antigo. O endpoint Windows e source/mirror coincidem em `c5f5448`, ainda sem `.sigset`. `Last-Modified` avançou, mas o conteúdo Unix não.
- **Verificação:** GET somente leitura dos endpoints, hash Git blob após normalizar CRLF/LF, busca de marcadores no conteúdo e leitura dos arquivos atuais via GitHub; nenhum instalador/teste/build/script executado.
- **Arquitetura:** sem mudança; ADRs, snapshots, requisitos, dependências, interfaces, notas e seleção inalterados.
- **Limites:** paridade instantânea não autentica canal nem fecha testes/política/revisão de P149. Gate A00 continua pendente.
