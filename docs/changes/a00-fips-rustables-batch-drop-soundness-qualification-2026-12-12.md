# A00 P148 — qualificação de soundness do `Batch`

- **Data:** 12/12/2026
- **Objetivo e escopo:** cruzar a análise P112 de `rustables::Batch` com as regras de validade/liveness da Rust Reference e confirmar o alcance pelo descarte seguro.
- **Mudança:** documentado que `Batch::new` e `drop(Batch::new())` formam caminho inteiramente seguro; os campos `buf` e `writer` são destruídos nessa ordem, liberando o `Box<Vec<u8>>` antes do writer com referência mutável de lifetime forjado. `finalize` também move o buffer sem encerramento explícito do writer.
- **Efeito/riscos:** o achado passa de invariante não demonstrado a defeito estático de soundness fortemente indicado que bloqueia adoção até revisão/correção upstream. A liveness exata de referências em unsafe Rust segue sem modelo formal completo; não se declara UB em runtime, crash ou exploração observados.
- **Pins/evidência:** `rustables 0.8.8`, checksum `9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d`; VCS `81e36090615defa5832847dcc54c63c008bc5c2e`; Rust Reference sobre validade de referências e ordem de drop.
- **Verificação:** leitura estática da fonte local do pacote e consulta da Rust Reference. Nenhum build, teste, Miri, sanitizer, syscall ou experimento executado. `git diff --check` aplicado às alterações documentais.
- **Critérios de aceite:** confirmar caminho de descarte só com API segura; separar o requisito de soundness dos limites dinâmicos; não misturar P57/alinhamento.
- **Decisão:** sem seleção ou integração; pontos continuam N/D; Gate A00 PENDENTE. Correção e revisão independente upstream recomendadas.
- **Arquitetura e snapshots:** sem mudança; ADRs e snapshots mantidos.
