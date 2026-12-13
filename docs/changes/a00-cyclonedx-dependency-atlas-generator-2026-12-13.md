# Registro de mudança — gerador de atlas CycloneDX

Data: 13/12/2026. Etapa: A00, tooling de evidências.

P228 adiciona o subcomando Rust `atlas cargo` para validar e agregar SBOM CycloneDX 1.6 em CSVs de nós, arestas e URLs VCS e resumo JSON. O módulo usa apenas `serde_json` e `sha2`, já existentes no crate. Foram geradas saídas para os três SBOMs P217/P218 e comparadas com P225: 2.365/2.365 arestas coincidem; contagem de purls e perfis diretos também coincidem.

O atlas-base preserva 353 URLs VCS como declaradas nos CycloneDX; P225 consolida 335 raízes após normalização/reconciliação. Três associações componente/perfil não têm URL no CycloneDX. A saída não substitui a reconciliação de pins e caminhos de licença P219/P220 que enriquece P225, nem emite SVG.

Verificações: `cargo fmt --manifest-path tools/mesh-architecture/Cargo.toml -- --check` passou; `cargo run --locked ... atlas cargo ...` compilou e gerou as saídas em Rust 1.100.1 Linux. O `cargo check` nativo Windows foi bloqueado pela ausência de `link.exe`. Nenhum teste foi adicionado ou executado. Sem mudança arquitetural, snapshot, dependência de produção, notas ou adoção; Gate A00 continua PENDENTE.
