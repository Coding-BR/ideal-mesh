# A00 P285 — rechecagem do bootstrap Windows Freenet

Data: 14/12/2026. Gate A00 continua PENDENTE; P149 segue aberto para a diferença entre bootstrap e updater híbrido.

## Objetivo, escopo, risco, interfaces e critérios

Reexaminar a cadeia do instalador PowerShell para Windows, distinguindo a assinatura do manifesto, o Authenticode dos executáveis e o `.sigset` híbrido. A pergunta é se `install.ps1` instala um binário sem verificação criptográfica quando OpenSSL não está disponível e se há evidência pública de que o workflow assina os bytes que publica.

Escopo: `scripts/install.ps1` e `.github/workflows/cross-compile.yml` em `freenet-core` no commit `fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0`, docs de release e o job Windows da release `v0.2.177` (`725d894a545d5c80abed12f53253413d800f336f`). Não executei o instalador, os binários ou testes locais.

Risco central: o bootstrap Windows tem uma segunda raiz de confiança, Authenticode, distinta do `.sigset` exigido pelo updater Rust. Interfaces observadas: `SHA256SUMS.txt`, `SHA256SUMS.txt.sig`, ZIP Windows, `Get-AuthenticodeSignature`, a identidade `CN=Freenet Project Inc` e o versionamento do executável. Critérios de aceite: traçar o fluxo real de download/validação/cópia, registrar o comportamento sem OpenSSL, conferir a assinatura do build publicado e dizer explicitamente se o instalador consome `.sigset`.

## Evidências

### Fluxo de instalação

`install.ps1` baixa o manifesto e `SHA256SUMS.txt.sig`; exige que o arquivo de assinatura exista e tenha 64 bytes. Com OpenSSL 3 ou superior no PATH, verifica a assinatura Ed25519 e interrompe diante de falha. Sem esse OpenSSL, emite aviso e continua para a checagem dos hashes e para Authenticode. O manifesto é analisado com rejeição de formato inválido, entradas duplicadas e arquivo esperado ausente; o ZIP do executável precisa corresponder ao SHA-256 listado.

Depois de extrair o executável, `Verify-AuthenticodeBinary` exige status `Valid`, timestamp RFC3161 e subject cujo CN contenha `Freenet Project Inc`. Falta de assinatura, assinatura inválida, timestamp ausente ou outro CN interrompem a instalação. A exceção para binário sem Authenticode é limitada a versão explicitamente pedida anterior a `0.2.131` e só quando a assinatura Ed25519 do manifesto foi verificada. Antes da cópia, o binário também precisa reportar a versão solicitada.

Portanto, no caminho atual `v0.2.177`, ausência do OpenSSL não equivale a aceitar um executável sem assinatura: o script deixa de validar criptograficamente o `.sig`, mas ainda exige Authenticode confiável no binário, além do hash. Isso reduz a severidade do fallback em relação ao `install.sh`, embora dependa da cadeia de certificados Authenticode do Windows.

### Publicação e execução observada

O job `Build for x86_64-pc-windows-msvc` assina `freenet.exe` e `fdev.exe` via Azure Artifact Signing em tags de release ou `workflow_dispatch`, com OIDC e timestamp RFC3161. Após a assinatura, uma etapa bloqueante exige status válido, timestamp e o CN esperado antes de os executáveis serem enviados aos artefatos consumidos pela etapa que monta o ZIP da release.

No run público da `v0.2.177`, o job Windows `150720069285` concluiu com sucesso. Os logs mostram a assinatura dos dois arquivos e a checagem de ambos como `Valid`, com subject `CN=Freenet Project Inc, O=Freenet Project Inc, L=Austin, S=Texas, C=US`. A verificação das fixtures release/recovery pelo próprio binário Windows também passou. Isto confirma o caminho de CI daquele corte, não uma instalação independente em um computador de usuário.

### Limite do bootstrap híbrido

`install.ps1` valida `.sig` Ed25519 quando OpenSSL 3+ está disponível e valida Authenticode nos executáveis; não solicita nem verifica `SHA256SUMS.txt.sigset`. Assim, a assinatura híbrida documentada para o updater não protege o bootstrap PowerShell como protege o update interno. A assinatura Authenticode é uma verificação separada e não deve ser descrita como verificação PQ do `.sigset`.

O código e o run consultados não comprovam que o script PowerShell servido no endpoint web corresponda sempre ao arquivo versionado, nem foram avaliadas as políticas de confiança/certificados Windows dos usuários. Também não rodei o instalador em PowerShell 5.1 ou 7; a fonte descreve o comportamento, enquanto o job de release verifica os binários no runner Windows.

## Resultado e pendências

P285 corrige a leitura anterior sobre Windows: o instalador verifica Authenticode nos executáveis efetivamente extraídos, e a release `v0.2.177` passou assinatura, timestamp e identidade no job Windows; as fixtures híbridas release/recovery também passaram no binário desse alvo. Se OpenSSL 3+ falta, o `.sig` deixa de ser validado, mas o executável continua sujeito ao Authenticode fail-closed.

P149 permanece aberto porque `install.ps1` não valida `.sigset`; o bootstrap shell Unix tem comportamento diferente e permanece pendente de política própria. Para fechar este ramo Windows, faltam execução de instalação nos ambientes declarados, comparação do script servido com o blob versionado e decisão explícita sobre como o bootstrap passará a consumir o trust set híbrido. Nenhuma nota de candidato ou arquitetura muda; Gate A00 continua PENDENTE. Nenhum teste ou build local foi executado.

## Fontes fixadas

- [`scripts/install.ps1`](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/scripts/install.ps1) — download, assinatura Ed25519 opcional conforme OpenSSL, checksum e verificação Authenticode do binário.
- [`.github/workflows/cross-compile.yml`](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/.github/workflows/cross-compile.yml) e [`docs/RELEASING.md`](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/docs/RELEASING.md) — assinatura Azure e critérios de validação antes do upload.
- [Job Windows da release `v0.2.177`](https://github.com/freenet/freenet-core/actions/runs/49001803660/job/150720069285) — assinatura Authenticode e verificação dos executáveis concluídas.
- [Release `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) — ZIP Windows e arquivos de manifesto publicados.
