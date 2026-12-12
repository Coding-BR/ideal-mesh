# Registro de mudança — A00-P121

- **Data:** 12/12/2026
- **Arquivos:** relatório P121 e índices/estado das fichas A00.
- **Mudança:** revisa tracking, falha e cleanup de entradas proxy NDP no gateway Linux.
- **Por quê:** seguir a fronteira de subprocessos do gateway destacada em P119 e fechar um estado local privilegiado adjacente ao TUN.
- **Riscos/interfaces:** se `ip neigh del` falhar sem apagar a entrada, `remove_proxy_ndp` já a removeu de `proxy_entries`; o evento de pool é consumido uma vez e o cleanup no shutdown não tenta novamente esse endereço. Pode restar proxy NDP para IP virtual sem mapping correspondente. Condição local; sem efeito remoto demonstrado.
- **Verificação:** leitura estática do FIPS SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, do call path do evento e dos testes-fonte. Sem build, testes, execução de `ip`, inspeção de estado do kernel ou tráfego.
- **Critérios de aceite:** seguir erro de remoção e lista de ownership até shutdown; confirmar se há retry; separar estado potencialmente residual de bypass NAT/exploração.
- **Decisão:** manter tracking em falhas e só descartá-lo após sucesso ou ausência confirmada; projetar ownership/reconciliação para entrada preexistente. Nenhuma fonte upstream ou arquitetura foi alterada.
