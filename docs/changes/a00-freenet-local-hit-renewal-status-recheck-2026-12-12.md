# Registro de alteração — A00 P191

- **Data:** 12/12/2026 (America/Sao_Paulo).
- **Objetivo:** atualizar a evidência da PR Freenet #6789 após P186.
- **Escopo:** status público, diff e fonte pinada da `main` e do head da PR, discussão da simulação e execução CI `48710388121`. Nenhum código ou teste upstream foi executado.
- **Resultado:** `main` em `825ee447` ainda estende a lease em todo local hit; head `346277e` deixa a lease viva sem extensão somente quando o gate atual pede renovação. A execução CI terminou Success em 11/12 e incluiu Unit & Integration e Simulation.
- **Limites:** a PR segue aberta e foi adiada além do patch freeze. Não há comparação diferencial de entrega de UPDATE com/sem a mudança; `unlinked_hosts` ainda aparece em dois seeds de `main`. O primeiro hop não garante progresso para a chave e o nó `freenet-hosted` já satura o limite reportado de dez renovações por tick; carga incremental é estimativa upstream não medida aqui. O último commit simplificador não teve rodada própria de revisão upstream.
- **Decisão:** hipótese plausível, guard estático coerente e CI aprovado, mas sem prova ponta a ponta ou gate de simulação atendido. Sem nota, CVSS, adoção ou mudança arquitetural. Matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P191-FREENET-LOCAL-HIT-RENEWAL-STATUS-RECHECK-2026-12-12.md](../analysis/A00-P191-FREENET-LOCAL-HIT-RENEWAL-STATUS-RECHECK-2026-12-12.md).
