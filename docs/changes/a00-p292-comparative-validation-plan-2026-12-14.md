# Registro de mudança — plano comparativo de validação A00 (P292)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** converter P291/P35 em perfis, comandos observados, casos de risco, critérios de aprovação e recibos por pin/candidato.
- **Escopo/interfaces:** FIPS `v0.5.3`, Freenet `v0.2.177`, rust-libp2p `v0.57.1`; perfis e testes A00 documentais. Não executa nem modifica candidatos.
- **Risco:** efeitos de host/rede em scripts, erro em confundir cross-check com runtime e comparação de projetos com camadas diferentes.
- **Resultado:** plano inclui replay ARM32 e rekey multi-peer FIPS; testes negativos de bootstrap/recovery e privacidade Freenet; limites/renovação Relay e profile Noise+QUIC rust-libp2p; execução condicionada a revisão da bancada P35 e requisitos do produto.
- **Arquitetura:** sem alteração; ADRs/snapshots mantidos, notas N/D e Gate A00 pendente.
- **Arquivos:** relatório P292, este registro, `README.md`, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/MATRIZ.md`.
- **Verificação:** leitura read-only por GitHub API de manifests, suites, scripts e workflows nos SHAs pinados; `git diff --check`. Nenhum teste, build, script ou tráfego foi executado.
- **Limites:** plano não é evidência de execução; os comandos/estados upstream são os observados nos pins indicados e não foram reconsultados nesta rodada.
