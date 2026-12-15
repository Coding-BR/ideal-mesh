# Contribuindo

Este repositório está na fase de governança e seleção técnica. A rede Ideal Mesh não está implementada.

## Antes de começar

1. Leia AGENTS.md, README.md, SECURITY.md e docs/SPEC-v0.9.md.
2. Leia ADR-0005 e os arquivos de docs/audit/ antes de tocar em dependências, protocolos ou código de rede.
3. Consulte docs/analysis/BASELINE.md para o estado e as pendências identificadas na preparação.

## Ordem dos gates

- **G0:** validar a ferramenta de governança Rust, registrar resultados reais, fixar toolchain/dependências e versionar Cargo.lock.
- **A00:** auditar candidatos com evidência reproduzível, fichas, matriz, riscos e revisão humana. Nenhum código upstream ou dependência de produção antes da decisão.
- **G1:** protótipo de identidade/transporte somente depois da aprovação de A00. Mantenha compartilhamento, acesso externo, dinheiro e automação desativados por padrão.

Um estado desconhecido deve continuar como N/D ou PENDENTE. Não marque uma capacidade como implementada/verificada sem evidência. Nunca execute scripts externos sem revisão e nunca use chaves ou dados reais em laboratório.

## Cada pull request

- Trate um objetivo por PR e registre escopo, interfaces, critérios de aceite, riscos e reversão.
- Atualize ADR, snapshot, changelog e relatório de mudança quando a arquitetura for afetada; para mudanças sem impacto arquitetural, registre isso explicitamente.
- Liste comandos realmente executados e resultados. Escreva não executado para verificações que não ocorreram.
- Peça revisão humana de segurança/licença antes de aceitar a fundação ou publicar uma release.

Use o modelo em .github/PULL_REQUEST_TEMPLATE.md.

## Testes locais offline no Windows

Se o linker MSVC não estiver disponível, os testes do workspace podem ser executados em um contêiner Linux local. O exemplo pressupõe Docker em modo Linux, a imagem `rust:1.100.1-slim` já disponível e um cache Cargo confiável e completo para o alvo Linux. Verifique a origem da imagem e use um cache dedicado sem pacotes privados. O comando não baixa imagens ou dependências.

Na raiz do repositório, em PowerShell, ajuste `$registry` se usar outro cache.

```powershell
$repo = (Get-Location).Path
$registry = Join-Path $env:USERPROFILE '.cargo\registry'
docker run --rm --pull never --network none --read-only --cap-drop ALL `
  --security-opt no-new-privileges --pids-limit 256 --memory 3g --cpus 2 `
  --tmpfs /tmp:rw,exec,size=3g `
  --mount "type=bind,source=$repo,target=/work,readonly" `
  --mount "type=bind,source=$registry,target=/registry,readonly" `
  -e RUSTUP_TOOLCHAIN=1.100.1-x86_64-unknown-linux-gnu `
  -e CARGO_HOME=/tmp/cargo -e CARGO_TARGET_DIR=/tmp/target -e CARGO_NET_OFFLINE=true `
  -w /work rust:1.100.1-slim sh -c `
  'mkdir -p /tmp/cargo; ln -s /registry /tmp/cargo/registry; rustc --version; cargo test --workspace --locked --offline'
```

Os testes marcados como ignorados exigem os ambientes específicos da CI. O contêiner compartilha o kernel do host Docker e não constitui aceite da bancada P35. A formatação pode ser verificada com `cargo fmt --all -- --check` em uma instalação com o componente `rustfmt` da versão fixada em `rust-toolchain.toml`.
