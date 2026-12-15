# Registro de mudança — restart e replay window por época FIPS (P389)

- **Data:** 14/12/2026.
- **Objetivo:** mapear o subcaso P292-FIP-04 em que o peer reinicia e estabelece uma NoiseSession por handshake novo enquanto o par ainda retém a sessão antiga em drain.
- **Escopo:** FIPS v0.5.3 fixado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `restarted_node`, `restart_revealed_by_our_rekey`, envio autenticado e slots current/previous.
- **Resultado:** o harness já recria Node com mesma identidade, startup epoch novo e sem peers, depois retém os primeiros frames do novo link para entrega após cutover. P389 propõe semear H antes do restart e provar janela anterior em H, frame novo baixo aceito na sessão corrente e replay antigo L recusado durante drain.
- **Limites:** desenho estático; sem teste/build. Expiração do drain, reconnect adicional, master/ARM32 e reachability natural seguem separados. Nenhum candidato, nota ou seleção alterados; A00/P35 pendentes.
- **Verificação:** source local no SHA fixado; leitura dos helpers de restart/rekey, retenção de packets, acesso a previous session e ordem do fallback de decriptação.
