# A00 P90 — origem e instalação de artefatos do updater Freenet

Data: 11/12/2026

Estado: leitura estática de `update.rs` e `auto_update.rs` no commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. Nenhum binário, download, teste ou fluxo de plataforma foi executado.

## Conclusão

O updater do binário aplica controles em série: busca os metadados da tag exata detectada, valida tag e URLs de assets, autentica o manifest de hashes com a assinatura-set obrigatória, confere o hash do artefato, valida a versão extraída e só então troca o executável. O código também restringe redirects HTTPS, limita tamanho/tempo de downloads e prepara a substituição de forma específica para Unix e Windows.

Na leitura desses caminhos, não encontrei asset instalado sem autenticação de manifest e checksum, downgrade acidental sem `--force`, nem redirect de release para HTTP, loopback, LAN ou host arbitrário. Isso é evidência estática limitada ao commit e aos ramos consultados, não certificação do updater em produção.

## Controles observados

- A lista de assets é obtida por tag exata; a resposta precisa repetir a tag solicitada. Cada `browser_download_url` exige HTTPS, host GitHub/CDN permitido e ausência de credenciais. Redirects de origens HTTPS bloqueiam downgrade e host fora da allowlist, além de limitar os saltos.
- `REQUIRE_RELEASE_SIGNATURE` está fixado em `true`. O updater valida `SHA256SUMS.txt.sigset` sobre os bytes exatos do manifest antes de confiar em qualquer hash; o arquivo instalado também precisa constar no manifest e coincidir com o SHA-256 esperado. O caminho macOS DMG usa o mesmo manifest assinado e exige hash para o DMG.
- A tag precisa ser semver mais nova que a versão corrente, salvo `--force`. A extração do binário Freenet recebe a versão esperada e verifica a versão reportada pelo executável antes da troca.
- Respostas JSON, manifestos e arquivos têm limites de tamanho; downloads grandes usam limite de bytes e timeout entre leituras. O binário novo é copiado para arquivo temporário exclusivo no diretório de destino e sincronizado antes da instalação.
- Unix substitui a entrada do executável com rename atômico e sincroniza o diretório. Windows move a versão anterior para backup, tenta instalar a nova e restaura a anterior se o segundo rename falhar.

## Limites restantes

- A proteção contra crash-loop é best-effort no caminho de binário: se não for possível capturar a versão conhecida como boa, o update prossegue com aviso e sem rollback; se o marcador de probation falhar após a troca, a nova versão fica instalada sem rollback automático.
- O caminho macOS de troca do bundle `.app` por DMG não participa do rollback automático de binário; o código deixa isso explícito e depende do limite de falhas do wrapper. Essa diferença entre plataformas precisa entrar na decisão de operação/fallback.
- Não foram validados em execução a política efetiva de certificados/proxy, os redirects e hosts de CDN, permissões/filesystems, lock do bundle, `rename` por SO, falhas de energia ou a recuperação de interrupção no meio da troca. O estado de proteção de branches/secrets do repositório de release continua fora deste escopo (P31).
- O update auxiliar `fdev` é melhor esforço e não bloqueia o restart do nó; ele não foi auditado aqui como binário independente.

Não atribuí severidade de vulnerabilidade, nota ou decisão de adoção. A00 continua PENDENTE.

## Evidência fixada

- Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`: [busca por tag exata e validação de metadata/assets](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L1824-L1994); [allowlist e redirects](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/auto_update.rs#L1075-L1135); [assinatura obrigatória](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L136-L158) e [verificação do manifest](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L1330-L1400); [checksum, versão e instalação](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L1020-L1200); [limites de download](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L1934-L2045) e [streaming cap](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L2378-L2455); [substituição do binário](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L3739-L4070); [exceção de rollback para `.app`](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L925-L1015).
- [P26 — atualização e telemetria](A00-P26-UPDATE-TELEMETRY-2026-12-11.md) e [P31 — fronteira das chaves de assinatura](A00-P31-RELEASE-SIGNING-BOUNDARY-2026-12-11.md) fornecem os contextos de probe, instalação e CI/release.
