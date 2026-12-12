# A00 P151 — instalador Freenet servido ao vivo

- **Data:** 12/12/2026
- **Objetivo e escopo:** verificar `https://freenet.org/install.sh` contra o source mirror, o commit web e o deploy GitHub Pages.
- **Mudança:** resposta HTTPS retornou 200 com validação TLS; o conteúdo integral coincide com `hugo-site/static/install.sh` no commit `5832f4d` após normalizar CRLF/LF. O workflow `48989853615` implantou esse SHA com build e deploy bem-sucedidos; Pages declara domínio `freenet.org` verificado e HTTPS enforced. A resposta servida contém o fallback sem OpenSSL 3 e a assinatura Ed25519 legacy.
- **Efeito/riscos:** fecha a incerteza de P150 sobre o endpoint e confirma a exposição da lacuna P149 no instalador servido. Comprometimento ou ataque não foi observado.
- **Pins/evidência:** web `5832f4ddb4becf17e7d53c3237326e6d8f4b482d`; ação `48989853615`; SHA-256 servidor `f2f0f77e4f2dbaf3a752e21056255a34411d5341e53d05cfeaf248256b9ab72`, source `7790de7fef907529a67d4d4db876f3eb5c765c94334e85ea997cf1e835db0754`.
- **Verificação:** GET via HTTPS com `curl`, status/TLS verificados, igualdade textual após normalização de line endings; metadata de Actions e Pages consultados. Nenhum script, teste, build ou instalação local executado; `git diff --check` aplicado à documentação.
- **Critérios de aceite:** resposta servida, cadeia de deploy e igualdade de conteúdo verificadas; alcance da conclusão limitado ao instante observado.
- **Decisão:** mantém-se bloqueio de recomendação do bootstrap até falha fechada/verificador portátil; sem nota ou adoção. Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança.
