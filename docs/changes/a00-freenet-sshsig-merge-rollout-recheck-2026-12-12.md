# Registro de alteração — A00 P192

- **Data:** 12/12/2026 (America/Sao_Paulo; consulta após 00:00 UTC de 13/12).
- **Objetivo:** resolver o estado contraditório da PR #6826 e atualizar o rollout da verificação SSHSIG em P149.
- **Escopo:** páginas da PR, `main` atual `825ee447`, release `v0.2.177`, fonte do instalador no site e endpoint `freenet.org/install.sh`. Leitura estática; API REST limitou a consulta e o host raw do GitHub recusou conexão nesta sessão.
- **Resultado:** Files/Checks e linhagem do `main` confirmam o merge, embora a aba de conversa ainda mostre Open. A release segue sem `.sshsig`; o endpoint servido (61.566 bytes) repete o hash normalizado de P187 e não contém SSHSIG. O fallback do core ainda prossegue com aviso sem asset/verificador.
- **Limites:** nenhum script, teste, build, artefato executável ou instalação foi executado; instalador Windows não rechecado.
- **Decisão:** P149 continua aberto até revisão da política fail-open e rollout verificável para release e instalador shell. Sem nota, adoção ou mudança arquitetural; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P192-FREENET-SSHSIG-MERGE-ROLLOUT-RECHECK-2026-12-12.md](../analysis/A00-P192-FREENET-SSHSIG-MERGE-ROLLOUT-RECHECK-2026-12-12.md).
