# A00 P149 — downgrade de assinatura no instalador inicial Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** fechar a análise do bootstrap anotada em P27 e distinguir a política de assinatura do instalador shell da política do updater Rust no mesmo commit Freenet.

**Escopo:** Freenet `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. Leitura estática de `scripts/install.sh`, dos testes-fonte `scripts/test-install-sh.sh`, de `crates/core/src/bin/commands/update/release_keys.rs`, `update.rs` e do workflow de publicação. Nada foi executado; o estado efetivamente servido por `freenet.org/install.sh` não foi verificado.

**Riscos do método:** não houve execução em macOS/Linux, download, inspeção de CDN/TLS, instalação ou validação do espelho externo. O efeito depende da disponibilidade local de OpenSSL 3 e da integridade do canal de distribuição.

**Interfaces e impacto:** bootstrap inicial dos binários `freenet` e `fdev`, assinatura de manifest e serviço iniciado pelo instalador. Não muda arquitetura ou protocolo Ideal Mesh.

**Aceite:** rastrear manifest → assinatura → checksum → binários; comparar com o verificador do updater; declarar precondições sem tratar hash como autenticação de origem.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Algoritmo escolhido pelo instalador | `scripts/install.sh` fixa a chave pública Ed25519 e busca `SHA256SUMS.txt.sig`. Com OpenSSL 3, valida a assinatura detached Ed25519 do manifest e depois valida SHA-256 dos arquivos. | O bootstrap não consome a assinatura híbrida `.sigset` do updater Rust; mesmo com OpenSSL 3, sua autenticação é Ed25519-only. |
| Backend indisponível | `find_openssl_v3` rejeita LibreSSL/OpenSSL anterior a 3 e verifica caminhos comuns do Homebrew. Em `verify_manifest_signature`, ausência do backend emite aviso e retorna sucesso; arquivo de assinatura ausente ou diferente de 64 bytes ainda falha. | O código deliberadamente prossegue sem verificar criptograficamente a assinatura quando não encontra OpenSSL 3. Validar o comprimento não autentica os bytes da assinatura. |
| Manifest e binários | O script baixa manifest e `.sig` de URLs GitHub `https://.../releases/download/v${version}/...`; obtém do manifest o hash do arquivo exato e confere os archives `freenet` e `fdev` antes da extração/instalação. | Sem verificação de assinatura, o hash só prova consistência entre artefatos baixados. Se manifest e archive forem substituídos juntos no canal confiado pelo instalador, o digest recalculado não autentica a origem. Um atacante de rede genérico sem controle/bypass de TLS não foi demonstrado. |
| Política do updater Rust | `release_keys.rs` declara `.sigset` como assinatura consumida pelo binário e exige Ed25519 **e** ML-DSA-87 (`REQUIRED`); descreve `.sig` raw Ed25519 como legado para instaladores e clientes antigos. O workflow exige os dois assets. | O controle mais forte existente no updater não protege a primeira instalação feita pelo shell: esse código só passa a executar depois que o bootstrap já aceitou e instalou o binário. |
| Testes-fonte | `scripts/test-install-sh.sh` codifica sucesso e aviso quando OpenSSL 3 não é encontrado, mantendo rejeição de assinatura ausente ou com tamanho incorreto. | A lacuna é comportamento intencional no commit e está coberta como expectativa do teste-fonte. Os testes não foram executados nesta análise. |
| Distribuição externa | O comentário do script diz que ele é espelhado em `freenet/web` e servido por `freenet.org/install.sh`. | A correspondência do espelho e do conteúdo atualmente servido permanece sem verificação; esta conclusão descreve somente o arquivo no commit fixado. |

## Resultado e classificação

**Downgrade de confiança no bootstrap documentado; autenticação fraca ou ausente conforme o host.** Na instalação inicial via `scripts/install.sh`, hosts com OpenSSL 3 verificam apenas Ed25519; hosts sem OpenSSL 3 (incluindo o caso que o próprio comentário associa ao LibreSSL padrão do macOS) mantêm somente consistência por SHA-256 do manifest baixado junto aos archives. A segunda política não autentica o manifest; a assinatura continua obrigatória apenas quanto a presença e tamanho.

O cenário de comprometimento requer controle da origem de release, da assinatura/artefatos, de um redirect/canal efetivo ou outra quebra de confiança TLS; não foi observado ataque, MITM ou instalação maliciosa. A evidência sustenta uma lacuna de integridade de supply chain no bootstrap e uma diferença explícita para a política híbrida do updater, não uma exploração remota demonstrada. P27 já havia registrado o fallback; P149 fecha a comparação cross-layer e confirma que o teste-fonte preserva o sucesso sem backend.

## Recomendação e limites

- Fazer o instalador falhar fechado quando não puder validar a assinatura ou empacotar/invocar um verificador portátil auditado. Não usar apenas o checksum do mesmo canal como fallback de autenticidade.
- Manter a política do bootstrap alinhada à versão e ao conjunto de algoritmos exigidos pelo updater; registrar exceções legadas e o suporte temporal explicitamente.
- Confirmar em revisão futura que o arquivo espelhado em `freenet/web` e o conteúdo servido no domínio coincidem com a fonte aprovada.
- Nenhum script, teste, build, download, instalação ou tráfego foi executado. Sem classificação CVSS, nota ou decisão de adoção.
- Matriz permanece N/D, revisão humana pendente e Gate A00 PENDENTE. Sem mudança de arquitetura, ADR ou snapshot.

## Fontes fixadas

- [`scripts/install.sh` no SHA auditado](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/scripts/install.sh#L312-L440)
- [Fluxo de download/verificação dos assets](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/scripts/install.sh#L1205-L1263)
- [Teste-fonte do caminho sem OpenSSL 3](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/scripts/test-install-sh.sh#L637-L668)
- [Descrição e algoritmos obrigatórios do `.sigset`](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update/release_keys.rs#L1-L104)
- [Workflow de publicação dos assets `.sig` e `.sigset`](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/.github/workflows/cross-compile.yml#L1008-L1025)
- [P27 — triagem de build/install](A00-P27-BUILD-INSTALL-SCRIPT-REVIEW-2026-12-11.md)
- [P90 — updater do binário e substituição por plataforma](A00-P90-FREENET-UPDATER-ARTIFACT-INSTALL-REVIEW-2026-12-11.md)

## Rechecagem do estado atual — P187 (12/12/2026)

O PR #6826 foi integrado ao main em `c5f6a27` às 21:03 no fuso de São Paulo. O instalador core agora tenta OpenSSH sem OpenSSL 3 e falha se uma assinatura SSHSIG presente for inválida. Nesse caminho, a ausência do asset ou de qualquer verificador segue retornando sucesso após aviso. A release mais recente consultada continua `v0.2.177` e não publica `.sshsig`.

O source mirror atual `freenet/web` (`c2427b9`) e `https://freenet.org/install.sh` servem o mesmo conteúdo após normalizar line endings, mas esse script não contém `sshsig` nem `ssh-keygen -Y verify`. Assim, o instalador shell público não recebeu a alteração do core. P149 permanece aberto até que o caminho servido e a política para releases sem assinatura/autenticador sejam resolvidos ou explicitamente aceitos. A cópia Windows não foi reconsultada neste passo; ver P152. Detalhes e hashes em [P187](A00-P187-FREENET-SSHSIG-MERGE-LIVE-DEPLOYMENT-RECHECK-2026-12-12.md).

## Rechecagem do PR #6829 — P188 (12/12/2026)

A PR permanece aberta na cabeça `cb16e61`, sobre a base `c5f6a27`. Ela torna o aviso de fallback inequívoco e instrui como obter um verificador, mas mantém retorno de sucesso e instalação quando não há assinatura/verificador utilizável. A ausência ou falha de download de `.sig` agora aciona tentativa de `.sshsig` em qualquer host; se também não houver autenticação, prossegue com checksum não autenticado. Assinatura presente inválida continua fatal. No instante da consulta, 8 checks tinham sucesso, 3 estavam pulados e 7 permaneciam em andamento, sem falhas. P149 segue aberto. [P188](A00-P188-FREENET-LOUD-UNVERIFIED-INSTALL-WARNING-REVIEW-2026-12-12.md).
