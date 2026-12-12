# A00 P142 — vínculo da chave em GET_VALUE

- **Data:** 12/12/2026
- **Objetivo e escopo:** revisar se a resposta Kademlia `GET_VALUE` precisa corresponder à chave consultada no rust-libp2p `v0.57.1`, SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.
- **Mudança:** documentado que o parser conserva `Record.key` sem associá-lo ao alvo da consulta e o handler emite `FoundRecord` sem comparação; os testes-fonte consultados só exercitam chaves correspondentes.
- **Por quê:** esclarecer a validação mínima que consumidores Ideal Mesh precisam executar antes de usar ou encaminhar dados retornados pela DHT.
- **Riscos/interfaces:** peer consultado pode responder com registro de outra chave; cliente que assume correspondência pode associar conteúdo à chave errada. O efeito depende do consumidor e não foi reproduzido.
- **Verificação:** leitura de parser, handler e testes-fonte no checkout upstream detached e limpo. Sem build, execução de teste, tráfego ou alteração upstream; `git diff --check` aplicado ao repositório Ideal Mesh.
- **Critérios de aceite:** rastrear chave consultada até o parser e o resultado de API, registrar cobertura existente e recomendação de validação local.
- **Decisão:** conferir a igualdade da chave solicitada e validar conteúdo/assinaturas antes do uso; matriz N/D e gate A00 permanecem pendentes.
- **Arquivos/índices:** relatório P142, README, CHANGELOG, `docs/audit/MATRIZ.md`, inventário de candidatos, ETAPA-00, ficha rust-libp2p e prontidão P23.
- **Arquitetura e snapshots:** sem mudança de arquitetura, ADR ou snapshot; nenhum código/dependência upstream integrado.
