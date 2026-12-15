# G0 P483 — atlas gráfico nativo

- **Objetivo** — entregar uma janela nativa para navegar pelos snapshots, comparar versões e exportar a vista SVG.
- **Escopo** — interface opcional da ferramenta de governança. Reutiliza o modelo P482. A opção desktop fica desativada no build padrão.
- **Dependência** — eframe 0.38.1, MIT ou Apache-2.0, com fontes padrão, Glow, X11 e Wayland. O projeto publica versões e mantém repositório público. A renderização requer suporte gráfico OpenGL e bibliotecas da plataforma. A dependência amplia a cadeia de compilação; os componentes transitivos permanecem no lock e requerem revisão antes de distribuição.
- **Alternativas** — Slint oferece interface declarativa e licença GPLv3, royalty-free com atribuição ou comercial. Para esta ferramenta, a API Rust imediata e a licença permissiva de eframe favorecem a implementação. O terminal P482 continua disponível em ambientes sem interface gráfica.
- **Fontes** — [manifesto eframe](https://docs.rs/crate/eframe/0.38.1/source/Cargo.toml), [releases egui](https://github.com/emilk/egui/releases), [licença Slint](https://github.com/slint-ui/slint/blob/master/LICENSE.md).
- **Riscos** — compatibilidade do backend gráfico varia por driver. A janela não comprova a implementação dos componentes do protocolo. Nenhuma dependência de produção do runtime é aprovada.
- **Interfaces** — novo recurso Cargo `desktop` e comando `atlas desktop`. Schemas de snapshots preservados.
- **Aceite** — compilar com o recurso, testar as interações do modelo e abrir uma janela em display virtual na CI. Executar Clippy e testes do workspace.
- **Reversão** — remover a interface opcional e suas dependências. Os comandos de terminal e os snapshots permanecem disponíveis.
- **Arquitetura** — alteração limitada à ferramenta de governança. Registrar a escolha do backend no ADR 0009.
- **Triagem de dependências** — a árvore Linux alcançável contém 194 pacotes, incluindo a ferramenta. A maioria declara MIT/Apache. `epaint_default_fonts` inclui OFL-1.1 e Ubuntu-font-1.0. `self_cell` oferece Apache-2.0 ou GPL-2.0-only. Preservar avisos e revisar licenças transitivas e de outros alvos antes de distribuir binários.
- **Consulta OSV** — em 15/12/2026, as versões alcançáveis consultadas não retornaram alertas para Linux (193 pacotes de registro) e Windows (151). A consulta [OSV](https://osv.dev/) cobre os dados disponíveis no momento e exige rechecagem antes de distribuição.
- **Verificação local** — Clippy estrito e testes desktop passaram em Linux. A janela foi aberta em Xvfb com OpenGL por software. O teste de entrada simulou seleção e zoom. A CI inclui compilação e testes Windows.
