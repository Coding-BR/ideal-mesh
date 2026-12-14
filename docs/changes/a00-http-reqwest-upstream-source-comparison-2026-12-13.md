# A00 P257 — comparação de http e reqwest

- **Data:** 13/12/2026
- **Objetivo:** comparar as duas linhas restantes P243, http@1.5.0 e reqwest@0.12.28, com os commits VCS indicados nos archives.
- **Resultado:** checksums e commits conferem com P219/P231; listagens Cargo coincidem com os archives (35/35 e 47/47 paths). Após excluir artifacts Cargo, 30/32 source blobs de http e 43/44 de reqwest coincidem. As diferenças são o bump de versão nos manifests originais e, em http, as linhas do changelog da release.
- **Verificação:** cargo package --list --no-verify --offline, comparação estática de OIDs e membership; git diff --check. Cargo.lock existe nos archives, não nos commits fixados, e foi tratado como artifact Cargo. Nenhum teste, build ou código do candidato executado.
- **Efeito:** com P255/P256, os cinco casos P243 agora têm comparação estática corrigida; nenhum archive é declarado integralmente reproduzido do commit.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
