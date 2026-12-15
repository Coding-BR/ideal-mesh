# A00 P447 — resolução APT e preparação dos pacotes

Data: 15/12/2026. A simulação P446 resolveu as 40 versões solicitadas em P444/P445 para um conjunto de 140 pacotes. Os `.deb` foram baixados para armazenamento privado e conferidos. Nenhum pacote foi instalado e nenhum candidato foi executado.

## Resultado

- O [workflow manual](https://github.com/Coding-BR/ideal-mesh/actions/runs/49576391885) passou no commit `7dc7f18d93bc749657e2260bac2d5c2cdbfe9070`, usando Ubuntu 24.04 amd64 e APT 2.8.4.
- O APT usou um arquivo de estado dpkg vazio, índices oficiais `noble`, `noble-updates` e `noble-security`, componentes main/universe e `--no-install-recommends`. A simulação e a impressão de URIs não instalaram pacotes.
- As três cópias `InRelease` do runner coincidiram com as assinaturas verificadas localmente em P444. Os registros dos 140 pacotes coincidiram em nome de arquivo, tamanho e SHA-256 com os seis índices autenticados.
- Todos os 140 arquivos foram conferidos novamente após a preparação, totalizando 194.710.364 bytes. As 40 versões solicitadas coincidem com os manifestos P444/P445.

O [manifesto P447](A00-P447-APT-RESOLVED-PACKAGES-2026-12-15.json) registra os pacotes, os hashes dos índices e do resultado da simulação. As saídas do APT, os arquivos assinados e os `.deb` ficam na mídia privada. O artefato do workflow tem retenção de sete dias.

## Limites

O estado vazio permite observar a resolução solicitada sem herdar os pacotes do runner. O conjunto não descreve a instalação real da [ISO P443](A00-P443-UBUNTU-SERVER-IMAGE-STAGING-2026-12-15.md), não inclui recomendações e não garante que todos os pré-requisitos de um sistema inicializável estejam presentes. Os índices são móveis e o resultado precisa ser revalidado após transferência.

Ainda é necessário conferir a compatibilidade com o estado instalado, validar a instalação offline e comprovar os builds na bancada autorizada. P35 e o Gate A00 continuam pendentes. [Plano P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).
