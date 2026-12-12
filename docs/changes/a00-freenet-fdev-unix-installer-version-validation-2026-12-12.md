# Registro de alteração — A00 P156

- **Objetivo:** revisar a checagem de versão de `fdev` no instalador shell e no E2E macOS.
- **Escopo:** documentação A00; `freenet-core` `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; relação com o mirror/deployment observado em P151.
- **Resultado:** `scripts/install.sh` valida versão exata de `freenet`, mas para `fdev` verifica presença e checksum do manifesto. O E2E exige assinatura Ed25519 validada, compara a versão de `freenet` com a esperada e aceita qualquer semver na saída de `fdev`. Nenhuma divergência real de artefato Unix/macOS foi observada.
- **Riscos e limites:** gap de coerência de versão; impacto depende de pacote `fdev` divergente. A assinatura autenticada protege o manifesto contra alteração não autorizada, mas não impõe que os dois bins tenham semvers iguais. A condição sem OpenSSL é coberta em P149; o E2E M2 falha na etapa posterior quando não vê log de assinatura.
- **Interfaces/arquitetura:** nenhuma interface Ideal Mesh alterada; sem mudança de arquitetura ou snapshot.
- **Critérios de aceite:** call sites do helper e as duas etapas E2E macOS (DMG e instalador shell) foram comparados; resultado não extrapola artefatos não inspecionados.
- **Verificação executada:** leitura estática e consultas read-only à API GitHub. Nenhum teste, workflow, script, binário ou instalação executado.
