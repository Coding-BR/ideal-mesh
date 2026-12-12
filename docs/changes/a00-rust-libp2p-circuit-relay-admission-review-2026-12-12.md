# A00 P139 — limites do servidor Circuit Relay v2

- **Data:** 12/12/2026
- **Objetivo e escopo:** revisar anúncio, limites de reservas e circuitos no rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; somente o comportamento de servidor.
- **Mudança:** registrado que a feature/servidor é opcional, mas autoanuncia HOP após endereço externo confirmado quando a aplicação compõe `relay::Behaviour`; documentados os defaults globais/por peer e o desvio N+1 nas duas cotas por peer.
- **Por quê:** completar a ficha do baseline de transporte em uma dimensão relevante para operação de relay próprio e disponibilidade descentralizada.
- **Riscos/interfaces:** o desvio está limitado pelos tetos globais e pelos rate limiters. A ativação de servidor depende da composição; anúncio automático pode não corresponder à intenção de produto. Não foi confirmada vulnerabilidade nem comportamento em execução.
- **Verificação:** leitura estática do checkout detached e limpo no SHA declarado, incluindo implementação e testes-fonte do crate `protocols/relay`. Sem build, testes, relay, conexões ou tráfego. `git diff --check` será aplicado ao repositório Ideal Mesh.
- **Critérios de aceite:** distinguir cliente e servidor relay, registrar defaults, localizar as condições de ativação e comparar os operadores/caminhos de inserção das cotas por peer.
- **Decisão:** tratar limites por peer como N+1 no commit auditado e manter serving relay como opt-in explícito no Ideal Mesh; derivar testes de fronteira antes de qualquer adoção.
- **Arquivos/índices:** relatório P139, README, CHANGELOG, `docs/audit/MATRIZ.md`, inventário de candidatos, ETAPA-00, ficha rust-libp2p e prontidão P23.
- **Arquitetura e snapshots:** sem mudança de arquitetura, ADR ou snapshot; nenhum código/dependência upstream foi alterado ou integrado. Gate A00 e pontuações permanecem pendentes/N/D.
