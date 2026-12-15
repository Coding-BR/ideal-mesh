# A00 P424 — rechecagem atual do Docker Desktop para o laboratório P35

Data: 15/12/2026. **Inventário somente de leitura; nenhum candidato, build, teste, tráfego de validação ou contêiner novo foi iniciado.**

## Objetivo, escopo e aceite

- **Objetivo:** atualizar o estado local observado para decidir se o Docker Desktop disponível pode ser tratado como bancada descartável P35.
- **Escopo:** SHA local/remoto do repositório, distribuições WSL, contexto e inventário de contêineres Docker, perfis ativos do Windows Firewall e seus padrões/logs.
- **Risco:** confundir política configurada ou `--network none` com isolamento de egress demonstrado; reutilizar o daemon compartilhado enquanto outros projetos estão ativos.
- **Aceite:** a bancada precisa ser descartável, com inputs e mounts controlados, saída bloqueada de forma verificável e recibo reproduzível. Esta consulta não satisfaz esses critérios.

## Estado observado

- `main` local e `origin/main` apontam para `e7fb1679c57b7cb9f0a79c8af74810af1b35b9c2`; a árvore estava limpa.
- `wsl --list --verbose` mostra somente `docker-desktop`, em execução, versão 2. O contexto Docker selecionado é `desktop-linux`.
- `docker ps --all` encontrou cinco contêineres de aplicação ativos em uma rede bridge compartilhada e um contêiner builder encerrado. Os nomes foram omitidos deste relatório para não publicar detalhes de outros projetos. Isso confirma que o daemon atual não está vazio nem dedicado ao Ideal Mesh.
- Os perfis Domain, Private e Public do Windows Firewall aparecem habilitados, mas `DefaultOutboundAction` é `Allow` nos três; `LogAllowed` e `LogBlocked` aparecem desabilitados. A interface ativa é Public e reporta conectividade Internet para IPv4 e IPv6.

O inventário do Docker e os padrões do Firewall não provam, por si só, o caminho de rede de um processo nem a decisão de filtro para cada fluxo. P341/P342 já registram falta de correlação por logs WFP; P340 aponta que as regras Hyper-V WSL observadas não demonstravam bloqueio de saída. A condição atual não fornece prova nova de egress negado. A presença de outros contêineres também torna inadequado reutilizar o daemon como laboratório descartável sem isolamento e limites verificados.

## Decisão para P35

P35 continua **não aceito**. Não criei, parei, removi ou inspecionei o conteúdo de contêineres; não alterei firewall, logging, WSL ou Docker; não instalei componentes nem executei candidato. A próxima evidência útil é uma VM/laboratório dedicado, com política efetiva de egress demonstrável antes de qualquer execução e com o conjunto exato de inputs/mounts registrado. As decisões G1 D1–D8 também seguem pendentes no P419.

Sem alteração de arquitetura, SPEC, ADR, pin de candidato ou seleção. Gate A00 permanece pendente.

## Fontes locais

- [P35 — matriz host/alvo](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) · [P340 — firewall Hyper-V do WSL](A00-P340-P35-WSL-HYPERV-EGRESS-CHECK-2026-12-14.md) · [P341 — firewall Windows](A00-P341-P35-WINDOWS-FIREWALL-BLOCK-RULE-RECONCILIATION-2026-12-14.md).
- [P342 — auditoria WFP](A00-P342-P35-WFP-AUDIT-READABILITY-RECHECK-2026-12-14.md) · [P343 — inventário de isolamento](A00-P343-P35-LOCAL-ISOLATION-INVENTORY-2026-12-14.md) · [P381 — proposta de rede Docker interna](A00-P381-DOCKER-INTERNAL-NETWORK-P35-CONTAINMENT-REVIEW-2026-12-14.md).
