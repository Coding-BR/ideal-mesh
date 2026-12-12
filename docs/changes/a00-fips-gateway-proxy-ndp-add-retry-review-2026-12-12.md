# Registro de mudança — A00-P123

- **Data:** 12/12/2026
- **Arquivos:** relatório P123 e índices/estado das fichas A00.
- **Mudança:** rastreia falha na inclusão proxy NDP desde a criação do mapping DNS até a reconsulta.
- **Por quê:** distinguir o retry do rebuild NAT da operação NDP separada, após as revisões de cleanup P121/P122.
- **Riscos/interfaces:** falha de `ip neigh add proxy` é apenas registrada; o VIP pode ter sido respondido por DNS e reconsultas do mapping existente não reemitem `MappingCreated`. Clientes que dependem do proxy podem ficar sem acesso ao VIP até mapping novo/ajuste externo. Condição local e topológica; sem exploração ou falha de rede demonstradas.
- **Verificação:** leitura estática do FIPS SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, de DNS/pool/event loop/NAT/retry, teste unitário fonte e script de integração. Sem build, testes, comando `ip`, estado de vizinhos ou tráfego.
- **Critérios de aceite:** seguir evento, resposta, falha, nova consulta e retry; comprovar que retry NAT não reaplica NDP; limitar efeito à disponibilidade condicionada.
- **Decisão:** manter pendência de inclusão e reconciliar com retry controlado ou auditoria de mappings ativos; preservar ownership de entradas preexistentes. Sem alteração upstream, arquitetural ou de snapshots.
