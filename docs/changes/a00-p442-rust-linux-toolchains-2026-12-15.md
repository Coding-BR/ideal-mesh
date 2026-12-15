# Registro A00 P442 — toolchains Rust Linux

Data: 15/12/2026.

- **Objetivo:** preparar instaladores Rust Linux x86_64 das versões declaradas pelos pins FIPS e Freenet para a mídia P35.
- **Escopo:** obter os arquivos oficiais e suas assinaturas em diretório privado, conferir assinatura com a chave publicada pelo Rust e registrar hashes. Nenhum instalador será executado.
- **Riscos:** uma chave obtida pela mesma infraestrutura de distribuição oferece confiança limitada. Registrar a impressão digital e comparar a publicação oficial com o perfil Keybase indicado pelo Rust. Revisão independente da origem permanece necessária.
- **Interfaces:** mídia privada P439–P441 e evidência documental. Sem instalação de toolchains no host ou mudanças no projeto candidato.
- **Aceite:** registrar tamanho, SHA-256, versão e resultado de verificação da assinatura para cada arquivo obtido. Não declarar a bancada aprovada.
- **Arquitetura:** sem mudança de arquitetura ou snapshots.

## Resultado

Os instaladores 1.94.1 e 1.95.0 foram baixados sem execução. As assinaturas passaram no `gpgv`, e os hashes coincidiram com os checksums publicados. As duas cópias da chave pública coincidiram. [Evidência](../analysis/A00-P442-RUST-LINUX-TOOLCHAIN-STAGING-2026-12-15.md).

A coleta não instala toolchains no host. A validação independente da identidade da chave e o inventário de ferramentas nativas permanecem pendentes.
