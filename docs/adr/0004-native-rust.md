# ADR-0004 — Rust nativo obrigatório
Status: decisão normativa v0.8; implementação de governança candidata, ainda não compilada. Complementa e prevalece sobre as escolhas de linguagem das versões anteriores.

Todo código próprio executável deve ser escrito em Rust: daemon, CLI, SDK de referência, módulos, adaptadores, ferramentas de arquitetura, testes, firmware compatível e interfaces nativas. Sem Go, Python, C#, JVM ou runtime JavaScript obrigatório. Usar Rust stable e Cargo; `no_std` no perfil Edge quando viável. WASM/WASI é opção de isolamento para extensões, não substituto obrigatório do runtime nativo. Aplicações de terceiros podem usar qualquer linguagem; integrações com bibliotecas e APIs nativas por FFI são permitidas quando necessárias, isoladas e justificadas em ADR. Se uma plataforma exigir código de integração não Rust, documentar e revisar a menor exceção possível, nunca duplicar a lógica principal. Não reescrever bibliotecas de criptografia, drivers ou sistemas de terceiros apenas para satisfazer a regra.

A automação documental Python foi removida do kit ativo e substituída por fonte Rust candidata. Atlas HTML/JS e SVG são exportações documentais para leitura offline, não runtime da rede. O futuro visualizador nativo deverá oferecer zoom, pan, comparação de snapshots e exportação SVG em Rust; avaliar egui/eframe ou Slint e registrar decisão e licenças. O código da rede não foi iniciado. O primeiro gate é compilar e testar a ferramenta de governança, congelar Cargo.lock e fixar toolchain/dependências antes de criar o daemon.

## Registro posterior de status — 14/12/2026

A expressão “implementação de governança candidata, ainda não compilada” no status original descreve o estado daquela versão do ADR. A ferramenta `mesh-architecture` foi compilada e seus seis testes passaram no G0 CI Linux, confirmado no relatório [P358](../analysis/G0-P358-GITHUB-ACTIONS-G0-CI-RESULT-2026-12-14.md). Isso atualiza somente o status da ferramenta de governança: o runtime de rede continua não iniciado, e este registro não aprova candidatos ou dependências de produção nem altera a decisão normativa Rust.

## Rechecagem posterior — 15/12/2026 (P425)

O workflow `Architecture documentation` passou no commit P424 `bcbe2060a8814117fec898dd11999be819ed6e49`, incluindo formatação, `cargo test --locked --workspace`, validação do snapshot, diff e atlas determinístico. O workspace ainda contém somente `tools/mesh-architecture`; isso confirma G0 nesse SHA, não valida candidatos A00, P35 ou o runtime de rede. [P425](../analysis/G0-P425-GITHUB-ACTIONS-P424-CI-RECHECK-2026-12-15.md).
## Atualização P483

O atlas da ferramenta de governança dispõe de janela Rust opcional com eframe. A escolha e seus limites constam no [ADR-0009](0009-desktop-atlas-toolkit.md). O runtime do protocolo continua sujeito ao gate A00.
