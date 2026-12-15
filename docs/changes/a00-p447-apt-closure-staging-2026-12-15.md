# Registro A00 P447 — mídia da resolução APT

Data: 15/12/2026.

- **Objetivo:** preparar o conjunto transitivo produzido pela simulação P446 para as 40 versões P444/P445.
- **Escopo:** conferir o plano APT contra os índices Ubuntu assinados, baixar os `.deb` para armazenamento privado e validar tamanho e SHA-256 de cada arquivo.
- **Riscos:** o estado dpkg vazio difere da instalação Ubuntu da ISO. O plano usa índices móveis e exclui recomendações. O conjunto ainda requer revisão e ensaio offline na bancada.
- **Interfaces:** mídia privada e manifesto público de proveniência. Nenhum pacote será instalado e nenhum candidato será executado.
- **Aceite:** todas as versões solicitadas constam do plano, todos os registros correspondem aos índices assinados e todos os arquivos baixados conferem com os hashes.
- **Arquitetura:** sem mudança de arquitetura ou snapshots.

## Resultado

A simulação P446 passou. Os 140 registros coincidiram com os índices assinados e os arquivos baixados passaram na conferência de tamanho e SHA-256. [Evidência](../analysis/A00-P447-APT-RESOLUTION-AND-STAGING-2026-12-15.md) · [Manifesto](../analysis/A00-P447-APT-RESOLVED-PACKAGES-2026-12-15.json).

A instalação offline e a compatibilidade com a ISO permanecem pendentes de ensaio autorizado.
