# Registro de mudança — endpoint do instalador Windows (P287)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** comparar o instalador PowerShell servido com o source do core e o mirror web atual.
- **Escopo/interfaces:** `install.ps1` em `freenet-core/main`, `freenet/web/main` e endpoint `freenet.org/install.ps1`. Nenhuma chave ou código alterado.
- **Resultado:** o endpoint respondeu HTTP 200; seu blob normalizado `c5f5448b` coincide com core/main e web/main. O script faz verificação Authenticode dos executáveis, mas não lê `.sigset`. P149 permanece aberto.
- **Arquivos:** relatório P287; README.md; CHANGELOG.md; docs/audit/ETAPA-00.md; docs/audit/CANDIDATOS.md; docs/audit/MATRIZ.md; docs/audit/FICHA-FREENET.md; este registro.
- **Verificação:** GET read-only e comparação Git blob; leitura estática do source. Nenhum instalador, teste ou build foi executado localmente.
- **Limites:** resultado pontual do endpoint; sem instalação, teste de certificados em host de usuário ou execução em host sem OpenSSL. Gate A00 continua PENDENTE.
