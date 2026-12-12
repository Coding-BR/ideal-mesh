# Registro de mudança — A00-P117

- **Data:** 12/12/2026
- **Arquivos:** relatório P117 e índices/estado das fichas A00.
- **Mudança:** revisa buffers `iovec`/`msghdr`/`cmsghdr`, limites GSO/`sendmmsg`, envios parciais e erros no worker Linux.
- **Por quê:** continuar a revisão das fronteiras próprias `unsafe`/FFI priorizadas no P109, agora pelo envio criptografado em lote.
- **Riscos/interfaces:** o buffer ancillary do UDP_GSO não expressa alinhamento para `cmsghdr`, criando UB potencial se seu endereço estiver desalinhado; EINTR/erro duro pode descartar o restante do grupo e grupos posteriores. Sem desalinhamento observado, reprodução ou gatilho remoto demonstrado.
- **Verificação:** código e testes-fonte do SHA FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353` lidos. Sem build, testes, Miri, sanitizer, sinais injetados ou tráfego.
- **Critérios de aceite:** verificar lifetime/limites dos ponteiros; seguir retorno parcial e erro até fila/contadores; não declarar UB ocorrido nem impacto remoto sem evidência.
- **Decisão:** recomendar storage alinhado para cmsg, retry de EINTR e isolamento de grupos de destino em erros. Nenhum código externo, dependência ou arquitetura foi alterado.
