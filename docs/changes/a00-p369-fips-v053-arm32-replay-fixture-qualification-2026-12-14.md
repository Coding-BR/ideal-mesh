# Registro de mudança — fixtures de replay FIPS ARM32 (P369)

- **Data:** 14/12/2026.
- **Objetivo:** corrigir o tamanho da replay window registrado em P296 e qualificar fixtures autenticadas possíveis no FIPS v0.5.3.
- **Escopo:** leitura estática do release `f4a5b4a8e61e340e6be7551608109a5c399f8353`, nos módulos Noise, wire FMP e decrypt worker.
- **Resultado:** `REPLAY_WINDOW_SIZE` é 2048. A sequência de alias com counter `2^32 + 1` continua dedutível. As fontes expõem seams para fixture pós-handshake Noise e o teste do worker FMP já sela frames em counter explícito; descrevi consistência necessária entre header, AAD, pacote e `DecryptJob`.
- **Arquivos afetados:** relatório P369, correção explicativa no P296, este registro e resumos README/CHANGELOG/ETAPA-00/CANDIDATOS/MATRIZ/FICHA-FIPS.
- **Verificação:** leitura de fonte no SHA fixado e `git diff --check`. Nenhum teste, build, candidato, emulador ou alvo ARM32 foi executado. Actions do Ideal Mesh, quando disparado pelo push, validará somente o workspace documental/de governança.
- **Arquitetura:** sem mudança; snapshots, ADRs, requisitos, dependências, interfaces de produto, pins, notas e seleção inalterados.
- **Limites:** desenho e previsão de resultado continuam sem confirmação em runtime ARM32; alcance por peer honesto e correção upstream permanecem abertos.
