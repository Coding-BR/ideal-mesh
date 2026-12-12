# A00 P149 — confiança do instalador inicial Freenet

- **Data:** 12/12/2026
- **Objetivo e escopo:** completar a leitura estática do bootstrap shell Freenet em `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, comparando a assinatura usada pelo instalador com o updater Rust.
- **Mudança:** documentado que o instalador usa a assinatura legacy Ed25519 `.sig`; com OpenSSL 3 ausente, avisa e prossegue sem validar a assinatura, embora exija arquivo e tamanho corretos e confira SHA-256 do manifest baixado junto aos archives. O updater exige `.sigset` Ed25519 + ML-DSA-87; os testes-fonte codificam o fallback sem OpenSSL como sucesso.
- **Efeito/riscos:** o bootstrap tem confiança mais fraca ou ausente conforme o host. O checksum não autentica a origem se manifest e artefato forem substituídos juntos. Comprometimento de origem/TLS/canal não foi observado; o espelho servido externamente não foi validado.
- **Pins/evidência:** Freenet `v0.2.176`, SHA `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`; fontes de installer, teste-fonte, release verifier e workflow citadas no P149.
- **Verificação:** leitura estática apenas. Nenhum script, teste, build, download, instalação ou tráfego executado; `git diff --check` aplicado à documentação.
- **Critérios de aceite:** separar Ed25519 legacy de `.sigset` híbrido, explicitar o caminho sem OpenSSL e não chamar checksum de autenticação.
- **Decisão:** sem aprovação/veto ou nota; manter risco pendente e recomendar falha fechada ou verificador portátil auditado. Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança; ADRs e snapshots mantidos.
