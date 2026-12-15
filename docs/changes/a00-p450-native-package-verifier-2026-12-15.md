# Registro A00 P450 — verificador dos pacotes nativos

Data: 15/12/2026.

- **Objetivo:** automatizar a conferência dos `.deb` preparados em P447–P449 contra um manifesto de referência fornecido pelo operador.
- **Escopo:** adicionar ao observador Rust uma verificação offline de nomes por SHA-256, tamanhos, arquivos ausentes, extras e divergentes. Comparar o manifesto embarcado com a referência.
- **Riscos:** a referência precisa ser autenticada separadamente. A leitura pressupõe mídia estável e não comprova assinaturas Ubuntu, resolução APT ou instalação.
- **Interfaces:** CLI `bundle native-verify MEDIA MANIFEST` e relatório JSON. Sem execução de pacotes ou candidatos.
- **Aceite:** testes positivos e negativos, rejeição de links e manifestos inválidos, validação da mídia privada preparada e CI do código próprio.
- **Arquitetura:** sem mudança de arquitetura, dependências ou snapshots.

## Resultado

O comando e os testes foram implementados. A compilação local e os testes do workspace passaram com o linker GNU LLVM fornecido pelo Rust. O comando conferiu 140 pacotes em cada uma das três mídias. [Evidência](../analysis/A00-P450-NATIVE-PACKAGE-VERIFIER-2026-12-15.md).

O comando não autentica a referência nem aceita a bancada. A CI do commit ainda deve ser verificada após o envio.
