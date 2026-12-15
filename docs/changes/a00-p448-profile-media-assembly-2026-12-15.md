# Registro A00 P448 — montagem da mídia por perfil

Data: 15/12/2026.

- **Objetivo:** reunir as entradas verificadas P439–P447 em diretórios privados por perfil e conferir sua integridade com o observador P438.
- **Escopo:** copiar fontes Git e tar, lock, cache e índice Cargo, pacotes Ubuntu assinados e toolchain Rust quando fixada. A ISO P443 permanece separada.
- **Riscos:** a cópia não comprova instalação, compatibilidade do cache ou build. A toolchain rust-libp2p segue sem decisão. Os inventários precisam de referência independente.
- **Interfaces:** diretórios privados de mídia e evidências públicas de hashes. Nenhum candidato ou instalador será executado.
- **Aceite:** comparar as cópias, verificar os inventários e registrar os limites de cada perfil.
- **Arquitetura:** sem mudança de arquitetura ou snapshots.

## Resultado

As três árvores passaram no inventário e na verificação P438. As cópias coincidiram com os registros anteriores, os 140 pacotes nativos e as assinaturas verificadas. A clonagem Git local sem checkout recuperou os pins esperados. [Evidência e hashes](../analysis/A00-P448-PROFILE-MEDIA-ASSEMBLY-2026-12-15.md).

O perfil rust-libp2p ainda não tem toolchain fixada. O build local adicional do observador encontrou linkers ausentes; a CI Linux cobre a compilação do código. Nenhum candidato ou instalador foi executado. P35 continua pendente.
