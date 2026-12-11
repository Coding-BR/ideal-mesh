# Ideal Mesh — especificação normativa v0.8

A especificação v0.7 integral encontra-se em `historico/SPEC-v0.7.txt` e no PDF histórico. Este adendo e ADR-0004 prevalecem sobre qualquer orientação anterior conflitante, inclusive referências a ferramenta Python provisória. As demais decisões (protocolo, daemon, segurança, módulos, nomes, Coolify, IA, pagamentos opcionais, dispositivos e redes físicas) permanecem vigentes como propostas.

## Requisitos novos
1. Código próprio nativo em Rust: daemon, CLI, módulos, adaptadores, ferramentas, testes e interface; firmware `no_std` para hardware compatível. FFI e integração mínima de plataforma somente por ADR. Aplicações externas interoperáveis por SDK/API não são limitadas a Rust.
2. Cargo Workspace como raiz; dependências e toolchain fixadas após o primeiro build aprovado, auditoria de licenças, SBOM, fmt, clippy, testes, análise de código e releases assinados. Não há binários compilados nesta entrega.
3. Atlas nativo em Rust como requisito: visualização 2D, zoom, pan, histórico, diff, exportação vetorial, evidência de cada mudança. HTML interativo e SVG são exportações documentais; não dependências do daemon.
4. Segurança antes de conectividade pública: autenticação, E2EE para dados privados, isolamento e mínimo privilégio, chaves locais, sem telemetria central obrigatória; sem prometer impossibilidade de rastreamento ou interceptação de metadados. Não desenvolver criptografia própria. Atualização de algoritmos mediante padrões e auditoria.
5. Sem VPS obrigatória, mas descoberta inicial e relays acessíveis exigem dispositivos participantes. Módulos, dinheiro real e controle de máquinas só mediante gates independentes. Não há moeda nativa implementada.
6. Gate inicial: compilar ferramenta Rust e executar seus testes; verificar atlas, diff e recibo; criar Cargo.lock; fixar versões; registrar commit e evidências. Depois implementar identidade, comunicação autenticada entre dois dispositivos e daemon/API, somente em laboratório. Teste negativo de autenticação e isolamento é obrigatório antes de exposição pública.

Leia `AGENTS.md`, `SECURITY.md`, `docs/adr/` e `docs/changes/0.8.md`. Estado: documentação e código de governança candidato, não rede funcional.
