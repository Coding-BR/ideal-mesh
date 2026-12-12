# Registro de mudança — A00-P111

- **Data:** 12/12/2026
- **Arquivos:** relatório P111 e índices/estado das fichas A00.
- **Mudança:** registra uma lacuna condicional de alinhamento no parser DNS `IPV6_PKTINFO` e documenta o caminho fail-open quando o ifindex não é encontrado.
- **Por quê:** revisar um buffer ancillary alcançado por pacote DNS antes de qualquer execução do candidato.
- **Riscos/interfaces:** `recvmsg`/`cmsghdr` e filtro de interface mesh. UB depende do endereço efetivo da variável local; truncagem não foi demonstrada. Não classifica exploração nem severidade.
- **Verificação:** fonte FIPS e teste-fonte lidos no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `libc 0.2.189` comparada ao `Cargo.lock`. Sem build, teste, Miri, sanitizer, fuzzing ou tráfego.
- **Critérios de aceite:** rastrear socket→ancillary parser→filtro; verificar alinhamento exigido; separar potencial UB de condição não reproduzida; manter gate e matriz pendentes.
- **Decisão:** recomendação documental de buffer com alinhamento explícito e tratamento de `MSG_CTRUNC`; nenhuma fonte upstream, arquitetura ou dependência foi alterada.
