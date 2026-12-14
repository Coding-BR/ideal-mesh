# Registro de mudança — revisão de geolocalização Freenet `main` (P361)

- **Data:** 14/12/2026.
- **Objetivo:** revisar estaticamente o fluxo de geolocalização com consentimento por app no SHA `8b109141a58928089ae87b7d12d454b48278865b` registrado em P360.
- **Fontes:** commit e arquivos públicos do GitHub: shim, shell bridge, página de permissões e teste-fonte do broker.
- **Resultado:** a shim encaminha mensagens e delega a decisão ao shell; há consentimento por app, concessão persistente local fora de modo hosted e revogação via `localStorage`. O app recebe coordenadas após a concessão e o broker não controla uso ou transmissão posterior pelo app.
- **Arquivos afetados:** relatório P361, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e ficha Freenet.
- **Verificação:** leitura estática das fontes no SHA fixado e `git diff --check`; nenhum candidato, build ou teste foi executado.
- **Arquitetura:** sem mudança; snapshots, notas e seleção inalterados.
- **Limites:** branch móvel separado do pin `v0.2.177`; P35 e Gate A00 continuam pendentes.
