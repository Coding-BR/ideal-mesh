# A00 P105 — catálogo de eventos da telemetria Freenet

- Revisado estaticamente o reporter no commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` e registrado o catálogo de 79 posições, incluindo a linha final `other`.
- Mapeadas as guardas existentes para nomes `EventKind`, chamadas standalone e 13 tipos periódicos. Testes presentes no fonte não foram executados.
- Separada cobertura do nome do evento de validação de `event_data`: tipos desconhecidos podem ser enviados e entram na contagem `other`; a lista não é uma allowlist.
- Documentados os filtros/amostragem descritos no código, sem tratá-los como configuração implantada verificada.
- Atualizados resumo executivo, ficha Freenet, inventário de candidatos e estado A00. Sem mudança arquitetural; snapshot v0.9 preservado.
- Sem build, testes, endpoint, collector implantado ou tráfego.
