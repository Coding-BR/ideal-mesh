# Registro de mudança — cobertura do overflow do nonce FIPS (P384)

- **Data:** 14/12/2026.
- **Objetivo:** separar a cobertura de `ReplayWindow` em `u64::MAX` do limite terminal de nonce nas rotas de envio.
- **Escopo:** FIPS v0.5.3 fixado no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; árvore `src` e critérios P292-FIP-03.
- **Resultado:** confirmados os guards independentes em `CipherState::advance_nonce` e `NoiseSession::take_send_counter`. Os testes `u64::MAX` encontrados no Noise exercitam recepção; a sequência de cifra cobre apenas 0→1→2; a reserva da fixture MMP só avança mil counters comuns. Foram especificados casos futuros separados de inline e reserva para worker, iniciando em `u64::MAX - 1`.
- **Riscos/limites:** leitura estática e busca textual em 343 arquivos Rust; não demonstra falha ou sucesso do guard em runtime e não fecha o fluxo FMP/ARM32.
- **Interfaces afetadas:** critério documental P292-FIP-03. Sem alteração de código candidato, dependências, arquitetura, SPEC, ADR, snapshot, notas ou seleção.
- **Verificação:** revisão do source no SHA fixado; `git diff --check`. Nenhum teste ou build executado.
- **Aceite:** cobertura atual delimitada e critérios de regressão registrados; P292-FIP-03, Gate A00 e aceite P35 continuam pendentes.
