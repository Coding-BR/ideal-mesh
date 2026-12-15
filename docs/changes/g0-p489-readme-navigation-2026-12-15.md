# G0 P489 — navegação do repositório

- **Objetivo** — tornar o ponto de entrada legível e facilitar a localização da especificação, das ferramentas e das decisões pendentes.
- **Escopo** — README e preservação do índice histórico em `docs/historico/`.
- **Riscos** — links relativos do índice precisam ser ajustados após a mudança de diretório. O conteúdo histórico contém estados antigos.
- **Interfaces afetadas** — documentação inicial e links de navegação. O código, os snapshots e os gates permanecem inalterados.
- **Aceite** — verificar os links locais do novo índice e do arquivo histórico, preservar o texto anterior e executar os checks do workspace.
- **Reversão** — restaurar o README anterior e remover o arquivo histórico criado nesta alteração.
- **Arquitetura** — sem mudança de arquitetura. A00 e P35 continuam pendentes.

- **Verificação** — 19 links locais do novo README e 35 do histórico válidos. O texto histórico foi comparado ao README do commit anterior após desfazer os ajustes de links. Formatação, Clippy estrito, testes do workspace e validação dos nove snapshots passaram em Linux. Testes que exigem ARM32 ou namespaces dedicados permanecem ignorados na execução padrão.
