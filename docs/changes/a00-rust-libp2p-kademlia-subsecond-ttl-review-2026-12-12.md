# A00 P143 — TTL subsegundo em Kademlia

- **Data:** 12/12/2026
- **Objetivo e escopo:** rastrear expirações de `Record` menores que um segundo no encoder e decoder do protocolo Kademlia rust-libp2p `v0.57.1`, SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.
- **Mudança:** documentado que `as_secs()` trunca TTL positivo subsegundo para `0`, valor que o decoder converte em `expires: None`; o encoder atende `PUT_VALUE` e respostas `GET_VALUE`.
- **Por quê:** registrar a condição de borda e a necessidade de preservar expiração no payload de dados da aplicação.
- **Riscos/interfaces:** peer remoto pode interpretar registro finito subsegundo como sem expiração; duração de armazenamento depende da configuração local do receptor. Uso subsegundo no Ideal Mesh não foi confirmado.
- **Verificação:** leitura estática da API `Record`, conversão protobuf e política de recepção no checkout upstream detached/limpo. `git diff --check` aplicado ao repositório Ideal Mesh; sem build, testes, tráfego ou reprodução.
- **Critérios de aceite:** seguir valor subsegundo até TTL protobuf e decodificação, consultar cobertura-fonte e recomendar tratamento sem afirmar impacto implantado.
- **Decisão:** evitar TTL subsegundo na DHT até corrigir a representação ou aplicar expiração no consumidor; matriz N/D e gate A00 pendentes.
- **Arquivos/índices:** relatório P143, README, CHANGELOG, `docs/audit/MATRIZ.md`, inventário de candidatos, ETAPA-00, ficha rust-libp2p e prontidão P23.
- **Arquitetura e snapshots:** sem mudança de arquitetura, ADR ou snapshot; nenhum código/dependência upstream integrado.
