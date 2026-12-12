# A00 P181 — revisão do WARN de stall-close QUIC do Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6800, incorporado em `v0.2.177`.
- **Escopo:** limiar e caminhos de stall-close QUIC, novos campos de log, cobertura do teste e inclusão potencial em `service report`.
- **Resultado:** os WARNs de fechamento nativo e fallback UDP agora registram `remote` e `age_secs` medidos no relógio do caminho. A decisão de fechamento e o limiar de oito timeouts sem progresso permanecem iguais no diff.
- **Privacidade:** `remote` contém IP/porta e é gravado no log local. `service report` pode incluir logs dos últimos 30 minutos; informa que IPs de peers são enviados, sanitiza caminhos mas não IPs, e exige confirmação no padrão interativo. O diff não demonstra adição a telemetria automática.
- **Limites:** o teste novo cobre apenas o ramo nativo. O PR sinaliza regressões em benchmarks estendidos; os números não estavam disponíveis na página pública consultada e nenhum benchmark foi executado nesta revisão. PR declara mutation check, fmt, clippy e 27 checks, não reproduzidos.
- **Decisão:** nenhuma nota muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P181-FREENET-QUIC-STALL-CLOSE-LOG-PRIVACY-REVIEW-2026-12-12.md](../analysis/A00-P181-FREENET-QUIC-STALL-CLOSE-LOG-PRIVACY-REVIEW-2026-12-12.md).
