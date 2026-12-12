# A00 P158 — revalidação de ownership em `rustables 0.9.0`

- **Data:** 12/12/2026
- **Objetivo e escopo:** conferir se a tag `rustables v0.9.0` removeu o padrão de lifetime/ownership documentado em P112/P148 e se o FIPS v0.5.3 pode resolvê-la.
- **Mudança:** criado [`A00-P158-RUSTABLES-090-BATCH-OWNERSHIP-FOLLOWUP-2026-12-12`](../analysis/A00-P158-RUSTABLES-090-BATCH-OWNERSHIP-FOLLOWUP-2026-12-12.md), com leitura estática da tag `80e5eb6f9193867820f68c134bdd49fadce492f4`, comparação do manifesto/lockfile FIPS e nota de inconsistência no comentário da assinatura `finalize`.
- **Efeito e risco:** o desenho observado repete o writer `'static` referenciando `Box<Vec<u8>>`, a ordem dos campos e o movimento do buffer em `finalize`; P148 segue sem correção visível. O FIPS declara `0.8.7` e fixa `0.8.8`, sem compatibilidade para `0.9.x`.
- **Verificação:** leitura estática de fontes/manifests/lockfile e referência à sintaxe padrão de versão do Cargo. Nenhum build, teste, Miri, sanitizer, syscall ou experimento upstream. O workflow de governança rodado automaticamente depois do commit não testa o crate upstream.
- **Decisão:** nenhuma nota ou seleção muda; A00 pendente.
- **Arquitetura e snapshots:** sem mudança.
