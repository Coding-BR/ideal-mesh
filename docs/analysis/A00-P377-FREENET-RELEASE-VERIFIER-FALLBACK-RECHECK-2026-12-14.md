# A00 P377 — rechecagem do fallback de verificador no bootstrap Freenet

Data: 14/12/2026. Revisão estática da branch pública `main`, dos testes-fonte e dos metadados da release `v0.2.177`. Nenhum teste, instalador, build ou script foi executado.

## Objetivo, escopo e aceite

**Objetivo:** atualizar a evidência de P288 sobre os critérios P149-C2, C4 e C5, verificando o comportamento atual do bootstrap Unix quando o host não tem verificador de assinatura.

**Escopo:** `scripts/install.sh` e `scripts/test-install-sh.sh` em `freenet/freenet-core/main`, mais a lista de assets da release GitHub `v0.2.177`. Não reavalia o endpoint ao vivo, o instalador Windows, a validade criptográfica dos assets nem o fluxo completo de instalação.

**Risco:** a presença de `.sig` e `.sigset` na release pode sugerir que toda instalação autentica o manifesto. Isso não vale para hosts sem OpenSSL 3+ quando a release não oferece `.sshsig`; o checksum obtido do mesmo canal não autentica o publicador.

**Interfaces afetadas:** bootstrap Unix e manifesto `SHA256SUMS.txt` do Freenet. Nenhuma interface, dependência ou arquitetura do Ideal Mesh é alterada.

**Aceite desta rechecagem:** identificar o SHA da branch e os blobs consultados; comparar a política documentada no source com o caminho implementado e os testes-fonte; listar os sidecars publicados; manter explícito que leitura estática não equivale a execução ou aceite de P149.

## Evidência pública consultada

- Branch `main`: `8b109141a58928089ae87b7d12d454b48278865b`.
- `scripts/install.sh`: blob `d550fdeeca3baae948932e33b8ae91b7f132abc4`.
- `scripts/test-install-sh.sh`: blob `82173b8af7bbd63e5185a43f0dc0926d54996d0e`.
- Release `v0.2.177`, publicada em `2026-12-12T17:45:49Z`: 16 assets. A lista contém `SHA256SUMS.txt.sig` e `SHA256SUMS.txt.sigset`; não contém `SHA256SUMS.txt.sshsig`.

## Resultado estático

O contrato comentado em `install.sh` (linhas 503–515) diz que `.sig` é verificado com OpenSSL 3+, depois tenta SSHSIG se `ssh-keygen -Y verify` estiver disponível. Se não houver verificador utilizável ou o release não publicar `.sshsig`, o instalador emite aviso e continua para a verificação de checksum. A implementação retorna `0` nesse último caminho (linhas 520–543). Uma assinatura presente que chega a um verificador e é inválida continua sendo erro; isso não corrige o caminho sem autenticação.

O teste-fonte em `test-install-sh.sh` (linhas 818–829) monta um `PATH` sem OpenSSL nem `ssh-keygen` e exige que a chamada avise e retorne `RC=0`. O arquivo ainda declara que o instalador nunca recusa por falta de verificador. Esses são resultados esperados no código de teste, não resultados de execução nesta análise.

Outro caso nos testes-fonte (linhas 750–763) cobre explicitamente a ausência de `.sshsig` sem OpenSSL 3+: espera aviso, checksum isolado e retorno `0`, mesmo que o argumento de `.sig` exista. Isso corresponde ao conjunto de assets da release consultada.

## Efeito nos critérios P149

- **C2 — não atendido:** a política atual permite continuar sem autenticar o manifesto. Na release observada, `.sshsig` está ausente; em hosts sem OpenSSL 3+ não há verificação de assinatura SSH alternativa.
- **C4 — não atendido:** o teste-fonte fixa a continuação sem verificador, em conflito com o critério de falha sem autenticação. Não houve execução do fluxo completo nem demonstração de que falhas impedem todos os efeitos de instalação.
- **C5 — parcial:** a release publica `.sig` e `.sigset`, mas não `.sshsig`, que é o fallback anunciado no source atual. Não foi feita nova auditoria do workflow de publicação ou dos bytes baixados.
- **C1, C3, C6, C7 e C8:** sem mudança nesta rodada; permanecem nos estados e com as lacunas descritas em P288 e nas rechecagens seguintes.

P149 e Gate A00 permanecem abertos. Nenhuma nota ou seleção de candidato muda.

## Limites e fontes

Não houve execução de testes, validação criptográfica, instalação, alteração de código upstream ou consulta ao endpoint web nesta rodada. Os metadados da release são observação do GitHub no instante da consulta.

- [Instalador Unix — branch consultada](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/scripts/install.sh#L503-L543)
- [Testes-fonte: falta de `.sshsig`](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/scripts/test-install-sh.sh#L750-L763) · [falta de qualquer verificador](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/scripts/test-install-sh.sh#L818-L829)
- [Assets da release v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)
- [P288 — critérios de fechamento](A00-P288-P149-BOOTSTRAP-CLOSURE-CRITERIA-2026-12-14.md)
