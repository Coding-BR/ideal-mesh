# A00 P444 — pacotes nativos Ubuntu preparados

Data: 15/12/2026. Foram preparados em armazenamento privado 36 pacotes `.deb` para os pré-requisitos nativos identificados no perfil FIPS Linux. Nenhum pacote foi instalado e nenhum candidato foi executado.

O [manifesto](A00-P444-UBUNTU-NATIVE-PACKAGES-2026-12-15.json) registra versão, arquitetura, tamanho, SHA-256, caminho no arquivo Ubuntu, dependências declaradas e índice de origem de cada pacote. Os arquivos binários e os índices assinados permanecem fora do repositório público.

## Verificação

- `gpgv` validou os três `InRelease` de `noble`, `noble-updates` e `noble-security` com a chave de arquivo `F6ECB3762474EDA9D21B7022871920D1991BC93C`.
- Os cinco índices comprimidos usados no manifesto coincidiram em tamanho e SHA-256 com os arquivos assinados. Os índices descomprimidos também coincidiram com seus hashes assinados.
- Os 36 registros do manifesto coincidiram com os índices descomprimidos. Os `.deb` baixados coincidiram com seus tamanhos e hashes, totalizando 128.519.600 bytes.
- A inspeção estática dos arquivos de dados confirmou os três headers UAPI citados em P311, o arquivo `dbus-1.pc`, a biblioteca e os links de libclang e o executável pkgconf. Nenhum conteúdo foi executado.

O [procedimento Ubuntu](https://documentation.ubuntu.com/security/software-integrity/archive-verification/) descreve a cadeia de assinatura e hashes. A [impressão digital publicada](https://documentation.ubuntu.com/security/software-integrity/image-verification/) identifica a chave de arquivo de 2018. A chave e os arquivos foram obtidos por HTTPS. A revisão independente da confiança inicial continua necessária.

## Limites

A seleção inclui metapacotes e implementações de GCC, binutils, make, Git, pkg-config, DBus, libclang e headers. Foram preferidos registros de segurança quando disponíveis, seguidos pelos de atualizações e da versão base. Os índices móveis podem mudar. Os arquivos assinados preservados com a mídia são necessários para revalidar esta coleta.

Esta seleção ainda não cobre a árvore transitiva completa nem comprova compatibilidade com o estado instalado pela [imagem P443](A00-P443-UBUNTU-SERVER-IMAGE-STAGING-2026-12-15.md). O resolvedor APT deverá produzir e verificar a lista completa em um ambiente de preparação autorizado, incluindo versões e alternativas. A instalação e a resolução offline ainda precisam de ensaio. Os perfis Freenet e rust-libp2p exigem sua própria conferência de requisitos nativos.

P35 e o Gate A00 continuam pendentes. A [proposta P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md) mantém os critérios de autorização e isolamento.
