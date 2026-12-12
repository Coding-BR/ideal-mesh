# Registro de mudança — A00-P114

- **Data:** 12/12/2026
- **Arquivos:** relatório P114 e índices/estado das fichas A00.
- **Mudança:** registra o alinhamento explícito do buffer SCM_RIGHTS, ownership por OwnedFd, fechamento no erro MSG_CTRUNC e os callpaths de RPC/listener.
- **Por quê:** fechar a próxima fronteira IPC priorizada no inventário P109 antes de avançar para outras famílias unsafe/FFI.
- **Riscos/interfaces:** recvmsg/SCM_RIGHTS e socket SOCK_SEQPACKET. Nenhum vazamento ou aceitação de control truncado confirmado; MSG_TRUNC não chega ao consumidor e uma chegada oversized local não foi exercitada.
- **Verificação:** fonte FIPS SHA f4a5b4a8e61e340e6be7551608109a5c399f8353 e testes-fonte pertinentes lidos. Sem build, testes, Miri, sanitizer, fuzzing ou tráfego.
- **Critérios de aceite:** seguir storage, flags, ownership em erro e callpaths; separar limitações demonstradas de robustez residual.
- **Decisão:** nenhuma falha Linux confirmada no recorte; sugerir exposição de MSG_TRUNC e testes de truncamento/CLOEXEC/múltiplos FDs para revisão upstream. Nenhum código externo, dependência ou arquitetura foi alterado.
