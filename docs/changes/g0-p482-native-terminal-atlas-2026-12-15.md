# G0 P482 — atlas nativo no terminal

- **Objetivo** — entregar visualização 2D interativa em Rust para consultar snapshots, comparar versões e exportar SVG.
- **Escopo** — ferramenta local de governança, sem dependências novas. O terminal apresenta nós e conexões, aceita zoom, deslocamento, seleção e histórico. A exportação usa o mesmo modelo de comparação.
- **Riscos** — a resolução do terminal limita detalhes e textos. As conexões representam dependências lógicas. O atlas não comprova implementação do runtime.
- **Interfaces** — novos comandos `atlas view` e `atlas svg` em `mesh-architecture`. A exportação recusa sobrescrever arquivos existentes.
- **Aceite** — testar viewport, comparação de nós e arestas, escape XML, exportação e sessão interativa. Executar Clippy e testes do workspace.
- **Reversão** — remover o módulo e os comandos novos. Os snapshots e exportações existentes permanecem intactos.
- **Arquitetura** — sem mudança de arquitetura do protocolo. Interface gráfica de desktop permanece planejada.
- **Verificação local** — formatação, Clippy estrito e testes do workspace passaram em Linux. O teste de CLI percorreu versões, seleção, zoom, exportação e recusa de sobrescrita.
