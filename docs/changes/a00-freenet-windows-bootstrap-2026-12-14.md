# Registro de mudança — bootstrap Windows Freenet (P285)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** distinguir assinatura Ed25519 do manifesto, Authenticode do executável e `.sigset` híbrido no instalador PowerShell; conferir o build Windows público.
- **Escopo/interfaces:** `install.ps1`, `cross-compile.yml`, docs de release e job Windows de `v0.2.177`. Nenhuma chave ou código alterado.
- **Resultado:** o instalador exige Authenticode válido, timestamp e CN esperado no executável extraído. Sem OpenSSL 3+, deixa de validar Ed25519 do manifesto, mas não libera executável sem Authenticode. O job público assinou e verificou `freenet.exe` e `fdev.exe`; o binário Windows também passou as fixtures release/recovery. O instalador não consome `.sigset`; P149 segue aberto.
- **Arquivos:** relatório P285; README.md; CHANGELOG.md; docs/audit/ETAPA-00.md; docs/audit/CANDIDATOS.md; docs/audit/MATRIZ.md; docs/audit/FICHA-FREENET.md; este registro.
- **Verificação:** leitura estática de source/workflow e logs públicos do job Windows. Nenhum instalador, script, teste ou build foi executado localmente.
- **Limites:** sem execução em máquina de usuário ou verificação do arquivo servido no endpoint; Gate A00 continua PENDENTE.
