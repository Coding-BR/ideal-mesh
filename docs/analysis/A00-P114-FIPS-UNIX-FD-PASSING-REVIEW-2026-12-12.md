# A00 P114 — passagem de descritores no IPC Unix do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar a passagem local de descritores via SCM_RIGHTS no FIPS, incluindo buffers ancillary, flags de recepção, ownership e callpaths de RPC/listener.

**Escopo:** FIPS v0.5.3 no commit f4a5b4a8e61e340e6be7551608109a5c399f8353; fontes src/native/fdpass.rs, client/mod.rs, client/codec.rs, mod.rs, seqpacket.rs e utils/sockbind.rs. Perfil prioritário Linux x86_64; diferenças de flags descritas pela fonte para macOS/FreeBSD foram registradas sem validação dinâmica. Revisão estática e leitura dos testes-fonte; sem build, teste, Miri, sanitizer, tráfego ou alteração upstream.

**Riscos do método:** não foram exercitados truncamento de controle, mensagens de chegada oversized, falha de fcntl em Darwin nem descritores extras. A cadeia ancillary observada é produzida por recvmsg no socket Unix; esta leitura não modela kernel defeituoso ou ABI incompatível.

**Interfaces e impacto:** sendmsg/recvmsg, SCM_RIGHTS, CMSG_SPACE/CMSG_LEN/CMSG_FIRSTHDR/CMSG_NXTHDR, OwnedFd, MSG_CMSG_CLOEXEC/MSG_CTRUNC, socket Unix de RPC e socket local de chegada SOCK_SEQPACKET. Sem mudança no protocolo ou na arquitetura Ideal Mesh.

**Aceite:** verificar alinhamento e tamanho de storage, flags, ownership em sucesso/erro/truncamento, vínculo entre bytes e descritor nos callpaths e cobertura existente; distinguir uma falha demonstrada de um endurecimento residual.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Storage e envio | fdpass declara CmsgBuf como [u64; 8], explicitando alinhamento de 8 bytes e 64 bytes de espaço. O envio calcula CMSG_SPACE(sizeof(c_int)), rejeita se não couber, verifica CMSG_FIRSTHDR e copia o valor do descritor como bytes em CMSG_DATA. Um sendmsg carrega no máximo um descritor por chamada. | Não se repete aqui a lacuna de alinhamento dos buffers byte de P111/P113. O espaço para o descritor enviado é conferido antes de preencher o cabeçalho. |
| Recepção e CLOEXEC | recv oferece os 64 bytes, repete EINTR e usa MSG_CMSG_CLOEXEC fora de macOS; a fonte registra que macOS aplica FD_CLOEXEC depois por fcntl. take_fds percorre todos os cabeçalhos com CMSG_FIRSTHDR/NXTHDR, copia payloads para inteiros e envolve cada resultado em OwnedFd. | No Linux, a flag solicita CLOEXEC atomicamente no recvmsg. A janela Darwin entre receber e aplicar fcntl é descrita no código e permanece fora da validação dinâmica deste recorte. |
| Truncamento e descarte | Após recvmsg bem-sucedido, os descritores recebidos são tomados como OwnedFd antes da verificação de MSG_CTRUNC. A função retorna erro se houve truncamento; a saída antecipada destrói o vetor e fecha os descritores já instalados. Se chegarem descritores adicionais sem truncamento, a API devolve um e descarta os demais, fechando-os por RAII. | A truncagem de control data falha fechada e a ordem observada evita deixar descritores recebidos abertos no caminho de erro. Não houve exercício de runtime. |
| Associação RPC | Wire::fill acumula bytes até linhas completas. Se o mesmo recvmsg trouxe um descritor, associa-o à última linha completa daquele read; se não completou linha, retorna InvalidData e fecha o OwnedFd. O servidor escreve a linha de resposta e o descritor no mesmo sendmsg. | O vínculo bytes/descritor é explícito, e o teste-fonte cobre resposta sem descritor, resposta com descritor funcional e descritor em read sem linha completa. |
| Listener | O daemon envia cada chegada com um descritor no socket local; FipsListener::accept exige um fd e passa os bytes ao parser de chegada. Se faltar fd ou o parser falhar, o OwnedFd local é descartado. O buffer de chegada é CHUNK=8192; o daemon constrói mensagens de chegada curtas e fixas. | O fluxo normal observado não depende de dados remotos para dimensionar a mensagem ancillary. accept não recebe uma flag MSG_TRUNC em Chunk; uma mensagem local SOCK_SEQPACKET oversized não foi testada. Isso fica como endurecimento/robustez residual, não como falha explorável demonstrada. |
| Testes-fonte | Existem testes de ida e volta do fd e fluxo de dados, reply sem fd, associação de linhas, chegada com fd e chegada sem fd. Não foi localizado teste-fonte específico para MSG_CTRUNC, CLOEXEC, múltiplos descritores ou mensagem de chegada truncada. | A cobertura relevante foi lida, não executada; esses casos continuam sem evidência dinâmica. |

## Resultado e classificação

**Nenhuma falha de alinhamento, vazamento de descritor ou aceitação de controle truncado foi confirmada no caminho Linux revisado.** O buffer tem alinhamento explícito, a flag de CLOEXEC é solicitada na recepção, a cadeia SCM_RIGHTS inteira é percorrida e MSG_CTRUNC causa erro depois de os descritores recebidos terem ownership RAII.

**Ressalva de robustez sem impacto demonstrado:** Chunk expõe tamanho e descritor, mas não as flags de recvmsg. Assim, FipsListener::accept não pode distinguir MSG_TRUNC em um registro de dados. O emissor examinado é o daemon e a mensagem de chegada atual é curta; nenhum caminho remoto que controle seu comprimento foi encontrado neste recorte. Uma revisão upstream pode expor/checar MSG_TRUNC no caminho orientado a registro e adicionar um caso de mensagem oversized.

O parser de take_fds também depende da estrutura ancillary válida entregue pelo kernel após recvmsg. A inspeção não fornece evidência de cabeçalho malformado emitido pelo kernel nem justifica classificar a subtração do comprimento como vulnerabilidade.

## Limites e próximos passos

- Conclusões limitadas ao commit FIPS v0.5.3 fixado e aos callpaths listados.
- Sem build, testes, Miri, sanitizer, fuzzing, tráfego, validação de permissões no host ou execução de binário.
- O socket de RPC segue a política Unix de permissões do FIPS; a configuração efetiva de deployment não foi medida neste exame.
- Para revisão humana/upstream: considerar expor MSG_TRUNC em Chunk para o caminho SOCK_SEQPACKET e cobrir truncamento de controle, descritores excedentes e CLOEXEC em testes isolados.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Passagem de descritores no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/fdpass.rs#L19-L274)
- [Leitor RPC e associação de resposta/descritor](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/client/mod.rs#L300-L339)
- [Aceitação e parser de chegada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/client/mod.rs#L671-L695)
- [Envio de resposta e chegada pelo daemon](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L1037-L1050)
- [Resposta RPC com o descritor](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L1341-L1353)
- [Política de acesso ao socket Unix](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/utils/sockbind.rs)
- [Linux man-pages: recvmsg, MSG_CTRUNC e MSG_CMSG_CLOEXEC](https://man7.org/linux/man-pages/man2/recvmsg.2.html)
- [Linux man-pages: macros e alinhamento ancillary](https://man7.org/linux/man-pages/man3/CMSG_NXTHDR.3.html)
- [Linux man-pages: SCM_RIGHTS e limite de descritores](https://man7.org/linux/man-pages/man7/unix.7.html)
- [P109 — inventário da superfície unsafe/FFI](A00-P109-FIPS-UNSAFE-FFI-SURFACE-INVENTORY-2026-12-12.md)
