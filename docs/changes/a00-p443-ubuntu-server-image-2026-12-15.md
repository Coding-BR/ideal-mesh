# Registro A00 P443 — imagem Ubuntu Server para P35

Data: 15/12/2026.

- **Objetivo:** preparar uma imagem Ubuntu Server 24.04 amd64 verificável para a bancada proposta em P427.
- **Escopo:** baixar a ISO oficial e seus checksums assinados em armazenamento privado, verificar a chave de imagem pela impressão digital publicada pelo Ubuntu e conferir o SHA-256 da ISO.
- **Riscos:** a imagem exige vários GB de transferência e espaço local. A confiança inicial na chave depende da referência de impressão digital consultada. A imagem exige revisão antes de instalação.
- **Interfaces:** arquivos privados de mídia e registro documental. Nenhuma VM, switch ou instalação no host.
- **Aceite:** assinatura válida com chave de imagem esperada, hash da ISO igual ao manifesto assinado, tamanho e limites registrados.
- **Arquitetura:** sem mudança de arquitetura ou snapshots. P35 continua pendente.

## Resultado

A ISO 24.04.5 amd64 foi baixada e seu SHA-256 conferido com o manifesto assinado. O `gpgv` identificou a chave de imagem publicada pelo Ubuntu. [Evidência](../analysis/A00-P443-UBUNTU-SERVER-IMAGE-STAGING-2026-12-15.md).

Nenhuma instalação, VM ou alteração de rede foi realizada. A bancada ainda exige aprovação e comprovação de isolamento.
