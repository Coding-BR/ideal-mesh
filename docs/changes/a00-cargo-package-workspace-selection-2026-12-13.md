# Registro de mudança — seleção de membros workspace na triagem P233

Data: 13/12/2026. Etapa: A00, revisão estática de empacotamento Cargo.

P244 identifica que os erros de `redb`, `gimli` e `object` vieram de membros default dos workspaces: P233 executou `cargo package` com o manifest raiz e sem `--package`, incluindo manifests auxiliares com dependências locais sem versão. Esses manifests não aparecem nos `.crate` dos pacotes principais. Os erros de processo permanecem no CSV, sem reempacotamento nem equivalência promovida.

Arquivos atualizados: relatório P244, relatório P233 e índices README, CHANGELOG, ETAPA-00 e MATRIZ. CSVs e hashes P219/P231/P233 preservados. Sem mudança de dependência, seleção, snapshot ou arquitetura. Nenhum teste, build, script ou código de candidato foi executado. Gate A00 permanece PENDENTE.
