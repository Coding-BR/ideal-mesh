# Registro A00 P444 — pacotes nativos Ubuntu

Data: 15/12/2026.

- **Objetivo:** preparar os pacotes nativos identificados para o perfil FIPS Linux na mídia privada P35.
- **Escopo:** verificar assinaturas dos índices Ubuntu Noble, conferir os hashes dos pacotes selecionados e registrar sua proveniência. A seleção inclui ferramentas de compilação, Git, DBus, libclang e headers Linux.
- **Riscos:** índices móveis podem mudar e versões podem divergir da imagem instalada. A seleção exige resolução completa de dependências na bancada. A confiança inicial na chave requer revisão independente.
- **Interfaces:** mídia privada P35 e documentação de evidências. Nenhum pacote será instalado e nenhum candidato será executado.
- **Aceite:** assinaturas válidas, hashes dos índices e dos pacotes conferidos, versões e limitações registradas.
- **Arquitetura:** sem mudança de arquitetura ou snapshots.

## Resultado

Foram preparados 36 pacotes, com 128.519.600 bytes. Três assinaturas, cinco índices e todos os hashes dos pacotes foram conferidos. A inspeção dos arquivos de dados confirmou os headers e componentes nativos identificados. [Evidência e limites](../analysis/A00-P444-UBUNTU-NATIVE-PACKAGE-STAGING-2026-12-15.md) · [Manifesto](../analysis/A00-P444-UBUNTU-NATIVE-PACKAGES-2026-12-15.json).

A resolução transitiva e a instalação offline continuam pendentes. Nenhuma VM foi criada e P35 segue sem aceite.
