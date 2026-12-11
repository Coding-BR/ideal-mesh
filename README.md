# Ideal Mesh — kit único v0.9 | Rust nativo

**Comece aqui.** Este pacote contém a especificação consolidada, histórico, mapas e código-fonte candidato das ferramentas de governança em Rust. Não é VPN, carteira, daemon ou rede funcional. Os snapshots 0.1–0.9 são propostas, não commits nem releases.

## Arquivos principais
- `docs/Ideal_Mesh_Documento_Final_v0.9.pdf`: documento integral com adendo normativo inicial.
- `docs/SPEC-v0.9.md`: regra atual, prevalece sobre o texto histórico.
- `AGENTS.md` e `SECURITY.md`: instruções obrigatórias para IA.
- CONTRIBUTING.md: fluxo de contribuição e gates.
- docs/analysis/BASELINE.md: análise inicial, estado real e próximas etapas.
- `architecture/atlas.html`: visualização documental offline com zoom, comparação e exportação. HTML/JS é apenas artefato documental; visualizador nativo Rust ainda planejado.
- `architecture/ideal_mesh_v0.9.svg`: mapa vetorial; `architecture/snapshots/`: nove versões históricas.
- `docs/historico/`: documentos anteriores preservados.
- `tools/mesh-architecture/`: ferramenta Rust candidata; sem dependência Python ativa.

## Etapa zero obrigatória
Leia `docs/audit/ETAPA-00.md` e `docs/audit/CANDIDATOS.md`; preencha as fichas e a matriz. Nenhum núcleo pode ser implementado antes do gate A00 aprovado.

## Primeira execução em ambiente com Rust stable (edição 2024)
```sh
cargo test --workspace
cargo run -p mesh-architecture -- check
cargo run -p mesh-architecture -- diff 0.8 0.9
cargo run -p mesh-architecture -- atlas
cargo run -p mesh-architecture -- receipt 0.9 x86_64 caminho/relatorio.json
```
O recibo exige Git limpo e relatório existente; é local e não assinado, não comprova a autenticidade do relatório. As dependências Cargo necessitam download inicial ou cache. Nenhum teste Rust foi executado nesta preparação. Em 11/12/2026, rustc/cargo 1.100.1 estavam instalados no ambiente; isso não valida o build nem a ferramenta. Antes de avançar, G0 deve compilar, corrigir, testar, formatar, fixar toolchain/dependências e versionar Cargo.lock. Não declarar que a ferramenta já funciona.

## Estrutura futura (não criada)
```
crates/{mesh-protocol,mesh-identity,mesh-transport,mesh-discovery,mesh-policy,mesh-routing,mesh-platform,mesh-sdk,mesh-edge}
apps/{meshd,meshctl,mesh-atlas,mesh-desktop,mesh-mobile}
modules/{mesh-names,mesh-host,mesh-send,mesh-share,mesh-vpn,mesh-wallet,mesh-pay,mesh-ai,mesh-web,mesh-sync,mesh-chat,mesh-storage,mesh-compute}
adapters/{coolify,android,ios,openwrt,industrial}
tests/{interop,security,network,hardware,benchmarks}
```
Rust nativo obrigatório para código próprio. Integrações mínimas exigidas pelo SO por ADR; sites de terceiros em qualquer linguagem. O protocolo permanece aberto. Não adicionar rede pública, finanças reais ou controle de máquinas sem autorização e gates de segurança. Preservar histórico e evidências de cada construção.

