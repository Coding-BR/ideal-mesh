# A00 — rastreamento parcial de chamadas e alcance (11/12/2026)

## Mudanças

- Criado `docs/analysis/A00-P2-CALLPATH-REVIEW-2026-12-11.md`, cobrindo caminhos Nostr/AsyncFd do FIPS, Zstd/JSON do Freenet e Noise/TLS/QUIC do rust-libp2p nos commits fixados.
- Registrado Rustls RUSTSEC-2026-0349 como caminho potencialmente alcançável pelo cliente QUIC do candidato: preferência pós-quântica, configuração compartilhada, cache padrão em memória e nome fixo comum. O impacto depende da resposta do peer; não houve reprodução.
- Mantidos RUSTSEC-2026-0626 (snow) e advisories restantes como itens pendentes de revisão; os caminhos observados não justificam marcar os crates como corrigidos ou sem risco.
- README e matriz passaram a apontar para P2; matriz continua N/D, sem seleção, integração ou mudança arquitetural.

## Método e limites

- Leitura estática dos commits FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353`, Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` e rust-libp2p `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.
- Nenhum código upstream foi compilado ou executado. Nenhum teste, fuzz, benchmark ou tráfego de rede foi executado; nenhum teste foi adicionado.
- Nenhum arquivo de produção, dependência, lockfile, snapshot ou arquitetura do Ideal Mesh foi alterado.
- A revisão de alcance é parcial; condições de peers, todos os alvos/features, licenças transitivas, validação de interoperabilidade e revisão humana seguem pendentes.

Rollback: reverter o commit desta documentação.
