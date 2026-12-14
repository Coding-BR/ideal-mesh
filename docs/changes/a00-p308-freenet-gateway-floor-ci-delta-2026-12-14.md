# Registro de mudança — delta da CI Freenet v0.2.177 (P308)

- **Data:** 14/12/2026.
- **Objetivo:** completar a revisão dos deltas de workflow entre os pins Freenet P25 e P292 que podem afetar a leitura de P35.
- **Escopo:** leitura read-only de `ci.yml`, `cross-compile.yml`, `mixed-version.yml` e dos scripts de análise do piso de versões no SHA `725d894a545d5c80abed12f53253413d800f336f`.
- **Interfaces afetadas:** documentação P35, ficha Freenet, Etapa 00, README e CHANGELOG; nenhuma interface de código ou snapshot.
- **Riscos e limites:** self-test usa fixtures locais e não autentica o `peer_id`; mixed-version baixa releases/imagens, usa Docker NAT e guarda logs. Resultado de source/YAML não equivale a resultado de CI, build ou egress real.
- **Critério de aceite:** registrar o self-test sintético, a nova configuração diagnóstica de logs no workflow mixed-version e o timeout 35→45 do canário; manter o workflow de rede fora do laboratório offline e Gate A00 pendente.
- **Resultado:** os deltas foram delimitados; não alteram targets declarados, nota ou seleção. Host P35 não aceito; nenhum candidato foi executado.
- **Verificação:** comparação read-only do GitHub e leitura estática dos arquivos fixados. Nenhum teste, build, benchmark ou workflow foi executado localmente.
