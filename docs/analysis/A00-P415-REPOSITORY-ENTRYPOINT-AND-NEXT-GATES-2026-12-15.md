# A00 P415 — ponto de entrada do repositório e próximos gates

Data: 15/12/2026. Revisão documental do estado corrente do repositório após P414. Nenhum candidato, build ou teste foi executado.

## Objetivo, escopo e aceite

**Objetivo:** fazer do README um ponto de entrada fiel para começar a análise e separar claramente o estado do runtime, a auditoria e as decisões pendentes.

**Escopo:** índice de relatórios recentes e navegação para SPEC, Etapa 00, matriz de validação e rebaseline de candidatos.

**Risco:** o README apontava P409 como relatório mais recente e não destacava os gates que proíbem interpretar o kit como runtime pronto ou candidato aprovado.

**Interfaces afetadas:** documentação e navegação do repositório. Nenhum código, API, dependência, licença, SPEC, ADR, snapshot, pontuação, seleção ou arquitetura muda.

**Aceite:** expor estado atual e caminhos primários; listar P410–P414 antes de P409; manter explícito que Gate A00/P35 e decisão de candidato continuam pendentes.

## Estado verificado

O README inicializava a lista dos arquivos principais por P409, apesar de os relatórios P410–P414 já estarem publicados. A SPEC v0.9 determina auditoria comparativa e ADR antes do núcleo, preserva a escolha da fundação como pendente e proíbe importar código ou incluir dependências de produção antes da decisão.

P409 registra que a ferramenta de governança é a única parte executável do workspace Ideal Mesh, enquanto os componentes de rede permanecem planejados; também registra P35 não aceito e nenhuma seleção. P414 refinou a camada do handshake FSP dentro do transporte FMP. O README agora oferece links diretos para essas evidências e para os documentos normativos.

## Limites

É uma atualização de orientação documental, não uma aprovação de gate. O estado continua: runtime Ideal Mesh não iniciado; Gate A00 pendente; P35 não aceito; candidatos não selecionados; execução comparativa não realizada. Sem teste/build, mudança de código, arquitetura, ADR, snapshot ou nota.
