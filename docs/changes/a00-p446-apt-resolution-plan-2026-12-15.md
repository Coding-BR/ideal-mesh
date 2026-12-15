# Registro A00 P446 — plano de resolução APT

Data: 15/12/2026.

- **Objetivo:** obter uma resolução transitiva preliminar dos pacotes P444/P445 para preparar a mídia P35.
- **Escopo:** executar APT em modo de simulação e impressão de URIs num runner Ubuntu 24.04 do GitHub, com estado dpkg vazio e índices oficiais autenticados. A execução será manual.
- **Riscos:** o estado vazio difere da instalação da ISO. Os índices mudam com o tempo e versões fixadas podem desaparecer. O resultado exige revalidação na bancada.
- **Interfaces:** workflow GitHub Actions somente leitura no repositório e artefato temporário de evidência. Nenhum candidato será executado ou pacote instalado.
- **Aceite:** resolver as versões fixadas, registrar URIs e índices assinados, comprovar que o estado dpkg temporário permanece vazio e verificar o resultado do workflow.
- **Arquitetura:** sem mudança de arquitetura ou snapshots.

## Resultado

O [workflow manual](https://github.com/Coding-BR/ideal-mesh/actions/runs/49576391885) passou. APT simulou 140 pacotes e imprimiu URIs com SHA-256. O estado dpkg temporário permaneceu vazio e não houve instalação. A conferência local e a preparação dos arquivos estão em [P447](../analysis/A00-P447-APT-RESOLUTION-AND-STAGING-2026-12-15.md).
