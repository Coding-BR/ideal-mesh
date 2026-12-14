# A00 P342 — consulta read-only da auditoria WFP para P35

Data: 14/12/2026. **Consulta somente de leitura; sem elevar privilégios, alterar política, habilitar logs ou iniciar tráfego.**

## Objetivo, escopo e aceite

- **Objetivo:** verificar se a auditoria WFP já disponível no host permite reconciliar a regra de bloqueio Windows e o push GitHub registrados em P341.
- **Escopo:** nomes locais de subcategorias AuditPol, leitura da política de auditoria WFP e eventos Security 5156/5157 nos três dias anteriores à consulta.
- **Risco:** interpretar ausência de eventos como prova de ausência de tráfego ou de política de auditoria desligada, quando a leitura da política não foi autorizada.
- **Aceite:** obter a política atual e eventos com dados suficientes para correlacionar aplicação, fluxo e decisão do filtro. O critério não foi satisfeito.

## Estado observado

- `auditpol /list /subcategory:*` listou as subcategorias localizadas `Conexão de Plataforma de Filtragem` e `Descarte de Pacote de Plataforma de Filtragem`.
- `auditpol /get` para ambas retornou `0x00000522` (“o cliente não tem o privilégio necessário”). Portanto, não foi possível ler se sucesso/falha estão habilitados; isso **não** demonstra que a auditoria está desligada.
- A consulta read-only de eventos Security 5156 e 5157, limitada aos três dias anteriores e a até 1.000 registros, não encontrou eventos correspondentes. A Microsoft descreve 5156 como conexão permitida e 5157 como conexão bloqueada pelo WFP; essas categorias dependem de auditoria habilitada. A ausência na consulta não mostra qual fluxo, aplicação ou regra processou o push e não prova que nenhum tráfego ocorreu. [Evento 5156](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5156) · [Configuração de auditoria de conexões WFP](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/audit-filtering-platform-connection) · [Evento 5157](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5157).

## Decisão para P35

A telemetria disponível nesta sessão é inconclusiva: a política não pode ser consultada com os privilégios atuais e não foram encontrados eventos 5156/5157 no intervalo pesquisado. P35 permanece **não aceito**; a regra Windows de P341 e o push ainda não estão correlacionados por fluxo. Uma próxima verificação precisa ler a política e os registros existentes em uma sessão autorizada, sem mudar a configuração, ou usar laboratório descartável com isolamento e telemetria previamente demonstráveis.

Não alterei privilégios, política, firewall ou logging; não consultei uma nova conexão; não executei candidato, contêiner, build ou teste. Gate A00 continua pendente.
