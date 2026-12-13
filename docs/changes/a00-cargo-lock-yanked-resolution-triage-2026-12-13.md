# Registro de mudança — locks e resolução yanked no P233

Data: 13/12/2026. Etapa: A00, triagem estática das falhas Cargo.

P245 relaciona os erros de lock de `base256emoji`/`base45` às entradas de pacote-raiz anteriores às versões dos manifests e registra que o archive `base45` contém lock atualizado e `dirty=true`. Em `hex-conservative`, `serde` e `serde_core`, os archives incluem locks que fixam as versões dependentes atualmente yanked, enquanto a resolução P233 consultou o índice atual. A triagem também encontra que `archive_vcs_dirty` fica `absent` em registros que falham antes de ler o archive; `base45` é exemplo direto, pois o arquivo traz `git.dirty=true`.

Arquivos atualizados: relatório P245, relatório P233 e índices README, CHANGELOG, ETAPA-00 e MATRIZ. CSVs e hashes preservados. Sem mudança de dependência, seleção, snapshot ou arquitetura. Nenhum teste, build, script ou código de candidato foi executado. Gate A00 permanece PENDENTE.
