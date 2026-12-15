# Registro A00 P445 — complemento nativo dos perfis

Data: 15/12/2026.

- **Objetivo:** preparar CMake para o caminho alternativo de AWS-LC em rust-libp2p e liblzma para o caminho pkg-config de Freenet.
- **Escopo:** revisar os caminhos estáticos P29, P36, P347 e P349 e obter os pacotes Ubuntu correspondentes pelos índices assinados já verificados em P444.
- **Riscos:** o caminho real depende do ambiente e dos overrides. As dependências transitivas e a compatibilidade com a instalação base ainda exigem resolução.
- **Interfaces:** mídia privada P35 e registros de proveniência. Nenhum candidato ou pacote será executado.
- **Aceite:** conferir os hashes dos pacotes contra os índices assinados, registrar versões e limites dos caminhos propostos.
- **Arquitetura:** sem mudança de arquitetura ou snapshots.

## Resultado

CMake, seus dados e os pacotes de liblzma foram preparados com hashes conferidos contra os índices assinados. A inspeção confirmou os componentes esperados. [Evidência](../analysis/A00-P445-NATIVE-PROFILE-SUPPLEMENT-2026-12-15.md) · [Manifesto](../analysis/A00-P445-UBUNTU-NATIVE-SUPPLEMENT-2026-12-15.json).

As dependências transitivas e os builds permanecem sem validação na bancada.
