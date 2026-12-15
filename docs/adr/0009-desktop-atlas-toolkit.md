# ADR-0009 — toolkit do atlas desktop

Estado — experimental para a ferramenta de governança, 15/12/2026.

## Decisão

Usar eframe 0.38.1 com egui, renderizador Glow e suporte X11/Wayland no recurso Cargo opcional `desktop`. O modelo do atlas e os snapshots permanecem independentes da janela. O build padrão conserva o terminal.

## Fundamentação

O [manifesto de eframe](https://docs.rs/crate/eframe/0.38.1/source/Cargo.toml) declara MIT ou Apache-2.0. O [projeto egui](https://github.com/emilk/egui/releases) mantém releases públicos. [Slint](https://github.com/slint-ui/slint/blob/master/LICENSE.md) oferece uma alternativa declarativa com GPLv3, royalty-free com atribuição ou licença comercial. A interface imediata em Rust atende ao mapa interativo com menor integração específica.

## Consequências

O recurso acrescenta dependências gráficas e requisitos de driver. O lock fixa versões. Licenças transitivas e distribuição precisam de revisão antes de release. O atlas de terminal continua disponível sem o recurso. A decisão não aprova dependências do runtime do protocolo.

Na triagem Linux, os 194 pacotes alcançáveis incluem fontes com OFL-1.1 e Ubuntu-font-1.0. `self_cell` oferece Apache-2.0 ou GPL-2.0-only. A distribuição deve preservar avisos aplicáveis e revisar os alvos adicionais.

## Reversão

Remover o recurso e a janela, preservando snapshots e comandos de terminal.
