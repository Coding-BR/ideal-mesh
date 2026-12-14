# Registro de mudança — resultados de interop no upstream posterior (P352)

- **Data:** 14/12/2026.
- **Objetivo:** verificar como o upstream `master` posterior ao candidato v0.57.1 corrigiu as imagens P350 e o que o run efetivamente executou.
- **Resultado:** no commit `7105dc9`, as imagens Native e Chromium construíram; Chromium registrou 10/10 resultados bem-sucedidos. Native registrou 22/25 sucessos QUIC v1 e 0/23 em WebRTC Direct; os logs mostram panic de seleção de `CryptoProvider` Rustls nos casos WebRTC Direct. Três pares QUIC falharam sem causa atribuída neste registro.
- **Limites:** trata-se de outro commit, workflow e input `test-plans@master` (SHA observado `12e2ff4`), não do candidato P292/P350. CI hospedado não satisfaz P35 e não aceita A00.
- **Fontes:** [relatório P352](../analysis/A00-P352-RUST-LIBP2P-POST-CANDIDATE-INTEROP-RESULTS-2026-12-14.md), run 48765916100 e jobs native/Chromium listados nele.
- **Verificações:** leitura dos Dockerfiles, manifest, workflow e logs/CSV publicados. Nenhum teste, build, container ou script executado localmente.
- **Arquitetura:** sem mudança; P292-LIB-03, P35 e Gate A00 continuam pendentes.
