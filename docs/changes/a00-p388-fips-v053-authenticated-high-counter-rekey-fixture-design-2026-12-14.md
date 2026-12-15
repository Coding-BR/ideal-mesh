# Registro de mudança — fixture de counter alto autenticado e rekey FIPS (P388)

- **Data:** 14/12/2026.
- **Objetivo:** mapear a sequência integrada de P292-FIP-04 para replay window da sessão antiga, cutover e janela independente na sessão nova.
- **Escopo:** FIPS v0.5.3 no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`; helpers `rekey_parity`, controle forged em `decrypt_forged`, retenção de frames antigos em `bloom` e caminho RX do Node.
- **Resultado:** o harness de dois nós dirige rekey real; uma nonce TX semeada produz counter alto autenticado via envio normal. Um frame previamente aceito e guardado testa rejeição antes e durante o drain, enquanto o primeiro frame da sessão nova testa aceitação de counter baixo. A janela release é 2048; `H = L + 2048` deixa o frame antigo fora dela.
- **Limites:** desenho estático; sem teste, build ou tráfego. Não fecha novo handshake após restart, master, ARM32, alcance natural ou recovery. Nenhum código candidato alterado; Gate A00 e P35 pendentes.
- **Verificação:** checkout local no SHA fixado; leitura dos helpers, replay, fallback current/previous e controle de ciphertext inválido. `git diff --check` será usado para os arquivos documentais.
