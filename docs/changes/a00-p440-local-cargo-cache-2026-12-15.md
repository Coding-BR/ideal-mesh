# Registro A00 P440 — cache Cargo local para P35

Data: 15/12/2026.

- **Objetivo:** identificar e preparar arquivos de registry já disponíveis localmente que correspondem aos checksums dos locks P292.
- **Escopo:** ler os `Cargo.lock` dos commits P439, comparar arquivos `.crate` do cache local por SHA-256 e copiar apenas os correspondentes para a mídia privada. Não executar Cargo nos candidatos.
- **Riscos:** o lock inclui dependências opcionais e alvos diversos. Um arquivo correspondente ao checksum não comprova origem do publicador, disponibilidade de índices ou completude do build offline.
- **Interfaces:** mídia privada P439, inventários P438 e evidência documental. Nenhum código candidato é importado ou executado.
- **Aceite:** registrar totais disponíveis, ausentes e fontes Git sem checksum de registry por candidato, validar hashes das cópias e manter lacunas explícitas.
- **Arquitetura:** sem mudança de arquitetura ou snapshots. P35 e A00 permanecem pendentes.

## Resultado

Todos os archives de registry dos três locks estavam disponíveis e passaram na comparação SHA-256 antes e depois da cópia. Foram preparados 448 para FIPS, 858 para Freenet e 623 para rust-libp2p. Nenhuma dependência Git consta nesses locks. Os locks também foram conferidos contra seus blobs Git. Os inventários P438 passaram nos diretórios atualizados. [Evidência e limites](../analysis/A00-P440-LOCAL-CARGO-CACHE-2026-12-15.md).

Os índices, toolchains e ferramentas nativas permanecem pendentes. Nenhum candidato foi executado.
