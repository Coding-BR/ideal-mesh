# Registro de mudança — comparação idle/rekey FIPS v0.5.3 e master (P364)

- **Data:** 14/12/2026.
- **Objetivo:** verificar se a semântica do purge idle do release v0.5.3 difere do master fixado em P360–P363.
- **Escopo:** leitura estática do sweep de sessões, timestamp de rekey pendente e testes-fonte dirigidos.
- **Fontes:** FIPS v0.5.3 no SHA f4a5b4a8e61e340e6be7551608109a5c399f8353 e FIPS master no SHA b3f89101f18eb8beeb3b25706df83231d5b9df72.
- **Resultado:** ambos os sweeps removem sessões estabelecidas pelo tempo desde last_activity de aplicação. No release, rekey_completed_ms só envelhece um slot pending e não é lido pelo purge idle. Testes de purge e transições de rekey existem separadamente; nas fontes dirigidas, não foi encontrado o sweep durante a sequência rekeyada. Lacuna limitada de cobertura, sem falha demonstrada.
- **Arquivos afetados:** relatório P364, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e ficha FIPS.
- **Verificação:** comparação de fontes e commits com SHAs fixos; git diff --check. Nenhum build, teste ou candidato executado.
- **Arquitetura:** sem mudança; snapshots, notas, seleção, ADRs e interfaces públicas inalterados.
- **Limites:** análise estática, sem reprodução de malha mista ou execução de versões distintas; P35 e Gate A00 pendentes.
