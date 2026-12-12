# Registro de mudança — A00-P115

- **Data:** 12/12/2026
- **Arquivos:** relatório P115 e índices/estado das fichas A00.
- **Mudança:** registra a resposta desigual a EINTR nos syscalls dos pares SOCK_SEQPACKET e do handoff SCM_RIGHTS, seguindo os efeitos em fluxo, listener e writer.
- **Por quê:** completar a revisão da fronteira IPC priorizada em P109 e fechar callpaths adjacentes a P114.
- **Riscos/interfaces:** recv/send/sendmsg, tarefas de fluxo/listener e entrega nativa. Interrupção local pode encerrar fluxos/listeners ou parar um writer; frequência e reprodução não foram medidas.
- **Verificação:** fontes do SHA FIPS f4a5b4a8e61e340e6be7551608109a5c399f8353 e testes-fonte pertinentes lidos. Sem build, testes, Miri, sanitizer, fuzzing ou sinais injetados.
- **Critérios de aceite:** seguir errno por wrapper e caller, separar fechamento intencional de erro transitório e limitar alegações a consequências demonstradas pelo código.
- **Decisão:** recomendar retry EINTR nos wrappers e cobertura isolada antes de qualquer adoção. Nenhum código externo, dependência ou arquitetura foi alterado.
