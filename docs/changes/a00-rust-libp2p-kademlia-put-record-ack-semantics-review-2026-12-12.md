# A00 P141 — semântica de ACK no Kademlia filtrado

- **Data:** 12/12/2026
- **Objetivo e escopo:** revisar quando respostas `PUT_VALUE` contam como sucesso de quorum no rust-libp2p `v0.57.1`, SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.
- **Mudança:** documentado que `FilterBoth` não condiciona ACK à aceitação/armazenamento pela aplicação; a suíte-fonte contempla quorum bem-sucedido com todos os receptores descartando os valores; e `publisher` alegado igual ao nó local causa retorno antes do filtro.
- **Por quê:** esclarecer o limite de confiança entre quorum de transporte e confirmação de dados no protocolo Ideal Mesh.
- **Riscos/interfaces:** aplicações podem interpretar `put_record` com quorum como persistência quando os receptores filtrados não armazenaram o valor; publisher não autenticado pode acionar o caminho de descarte silencioso. Leitura estática, sem reprodução.
- **Verificação:** leitura de implementação e testes-fonte de `behaviour`, `protocol` e handler no checkout upstream detached e limpo. Sem build, testes executados, tráfego ou alteração upstream; `git diff --check` no repositório Ideal Mesh.
- **Critérios de aceite:** rastrear evento filtrado, resposta Kademlia, contagem de sucesso/quorum e teste-fonte de descarte, e registrar limite para o desenho do Ideal Mesh.
- **Decisão:** tratar sucesso do Kademlia como resposta RPC, não recibo de armazenamento; validar publisher/conteúdo em camada própria e desenhar recibo autenticado se necessário.
- **Arquivos/índices:** relatório P141, README, CHANGELOG, `docs/audit/MATRIZ.md`, inventário de candidatos, ETAPA-00, ficha rust-libp2p e prontidão P23.
- **Arquitetura e snapshots:** sem mudança de arquitetura, ADR ou snapshot; gate A00 e pontuações permanecem pendentes/N/D.
