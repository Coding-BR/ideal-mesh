# Registro de mudança — rebaseline da matriz A00 (P305)

- **Data:** 14/12/2026.
- **Objetivo:** alinhar o início da matriz central aos resultados P301–P304 sem converter evidência parcial em nota ou seleção.
- **Escopo:** matriz, plano P292, auditoria ETAPA-00 e registros de navegação; sem reconsulta a upstreams.
- **Interfaces afetadas:** apenas documentação de estado e índice A00; sem alteração de código, dependências, protocolo, ADR ou snapshot.
- **Riscos e limites:** a consolidação herda os limites por fonte/SHA registrados em P301–P304; não é nova avaliação técnica nem aprovação humana.
- **Critério de aceite:** matriz registra o limite da cobertura Freenet e a inexistência de runtime próprio, mantém N/D e não promove componentes planejados.
- **Resultado:** P301–P304 aparecem na matriz; Freenet P292-FRE-03 fica condicionado à implementação futura após Gate A00; FIPS, Freenet e rust-libp2p continuam sem nota/seleção.
- **Verificação:** conferência documental e `git diff --check`; nenhum teste, build, benchmark ou consulta externa foi realizado.
