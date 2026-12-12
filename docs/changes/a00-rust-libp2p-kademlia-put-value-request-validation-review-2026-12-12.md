# A00 P144 — validação do pedido PUT_VALUE

- **Data:** 12/12/2026
- **Objetivo e escopo:** revisar presença do `record` e igualdade de chave no parser de pedidos `PUT_VALUE` do rust-libp2p `v0.57.1`, SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.
- **Mudança:** registrado que a requisição transforma `record` ausente em objeto default vazio e ignora a chave externa; o encoder emite ambas as chaves iguais, mas o decoder não valida esse invariante.
- **Por quê:** avaliar a rejeição de mensagens malformadas na fronteira da DHT antes de eventual adoção do candidato.
- **Riscos/interfaces:** com `MemoryStore` default, registro vazio pode ocupar uma entrada se houver capacidade; efeito limitado, sem privilégio extra demonstrado. Ideal Mesh não integra libp2p no estado atual.
- **Verificação:** leitura estática do schema protobuf, encoder/decoder, handler, comportamento e MemoryStore no checkout upstream detached/limpo; `git diff --check` no Ideal Mesh. Sem build, teste, tráfego ou reprodução.
- **Critérios de aceite:** rastrear pedido omitido/divergente até parser e store, comparar com comportamento da resposta, registrar cobertura-fonte e limitar a conclusão ao efeito demonstrado.
- **Decisão:** caso rust-libp2p seja adotado, rejeitar `record` ausente e chaves divergentes; matriz N/D e gate A00 permanecem pendentes.
- **Arquivos/índices:** relatório P144, README, CHANGELOG, `docs/audit/MATRIZ.md`, inventário de candidatos, ETAPA-00, ficha rust-libp2p e prontidão P23.
- **Arquitetura e snapshots:** sem mudança de arquitetura, ADR ou snapshot; nenhum código/dependência upstream integrado.
