# Registro A00 P446 — plano de resolução APT

Data: 15/12/2026.

- **Objetivo:** obter uma resolução transitiva preliminar dos pacotes P444/P445 para preparar a mídia P35.
- **Escopo:** executar APT em modo de simulação e impressão de URIs num runner Ubuntu 24.04 do GitHub, com estado dpkg vazio e índices oficiais autenticados. A execução será manual.
- **Riscos:** o estado vazio difere da instalação da ISO. Os índices mudam com o tempo e versões fixadas podem desaparecer. O resultado exige revalidação na bancada.
- **Interfaces:** workflow GitHub Actions somente leitura no repositório e artefato temporário de evidência. Nenhum candidato será executado ou pacote instalado.
- **Aceite:** resolver as versões fixadas, registrar URIs e índices assinados, comprovar que o estado dpkg temporário permanece vazio e verificar o resultado do workflow.
- **Arquitetura:** sem mudança de arquitetura ou snapshots.
