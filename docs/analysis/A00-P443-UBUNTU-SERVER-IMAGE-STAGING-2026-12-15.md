# A00 P443 — imagem Ubuntu Server preparada

Data: 15/12/2026. A imagem Ubuntu Server 24.04.5 amd64 foi baixada em armazenamento privado para revisão da bancada P427. Nenhuma instalação ou VM foi iniciada.

| Campo | Evidência |
|---|---|
| Imagem | `ubuntu-24.04.5-live-server-amd64.iso` |
| Tamanho | 4.080.486.400 bytes |
| SHA-256 | `97f3d7ffb032c3eb3b23d2c8be9cc76e60c2c1f2c0146ba5ba9fe01cafae0fd8` |
| Chave de assinatura | `843938DF228D22F7B3742BC0D94AA3F0EFE21092` |
| Resultado | `gpgv` validou `SHA256SUMS.gpg` sobre `SHA256SUMS`. O SHA-256 da ISO coincide com a entrada assinada. |

## Proveniência

A ISO e os dois arquivos de checksum vieram da [página oficial da versão](https://releases.ubuntu.com/24.04.5/). O chaveiro veio do [arquivo oficial Ubuntu](https://archive.ubuntu.com/ubuntu/project/ubuntu-archive-keyring.gpg). A impressão digital do signatário coincide com a chave de imagem de 2012 publicada na [documentação de verificação Ubuntu](https://documentation.ubuntu.com/security/software-integrity/image-verification/).

O chaveiro e a documentação foram consultados por HTTPS. A confiança inicial na impressão digital deve ser confirmada por uma referência independente na revisão. Os arquivos privados precisam ser revalidados após transferência.

A preparação cobre a imagem de instalação. Pacotes adicionais, ferramentas nativas, configuração do host e evidências de isolamento ainda exigem revisão. O aceite P35 e o Gate A00 continuam pendentes. [P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).
