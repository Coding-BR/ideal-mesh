# A00 P193 — revisão da PR Freenet #6829 sobre instalação sem verificação

Data: 12/12/2026 (America/Sao_Paulo; consulta após 00:00 UTC de 13/12).

## Objetivo e aceite

Atualizar P188 após a PR #6829 mudar de head e revisar se a proposta fecha o downgrade de autenticação de P149. Aceite: distinguir aviso ao usuário, verificação efetiva da assinatura e gate de publicação de release; conferir a última revisão do teste contra o workflow atual.

## Escopo e método

Leitura estática das abas públicas da #6829, dos commits `e0bd5d2` e `cb16e61`, do `scripts/install.sh` no diff e do workflow `cross-compile.yml` na base `825ee447`. `git ls-remote` confirmou o head remoto da PR em `cb16e61c67bfe32012e32ca230949d1b860135a9` e o `main` em `825ee447e15542ae51708069682b24802a01a0cb`. Nenhum checkout, teste ou script upstream foi executado. A página expõe contagem de checks, mas não foi possível confirmar o resultado final de cada check nesta leitura.

## Evidências

| Fronteira | Evidência | Conclusão limitada |
|---|---|---|
| Estado e head | A PR segue aberta. A conversa/aba de arquivos exibe um commit, enquanto commits/checks mostram dois; o ref remoto e a linhagem confirmam `e0bd5d2` seguido por `cb16e61`, sem mudança do `main`. | A contagem nas abas é inconsistente, mas o head foi identificado; a alteração não foi integrada. |
| Comportamento proposto | `e0bd5d2` adiciona aviso que identifica a assinatura como não verificada, explica que o manifest de checksums também não é autenticado e fornece instruções para obter um verificador. A mensagem termina informando que a instalação continuará. | A transparência melhora, mas o instalador ainda aceita e executa binários cuja origem não foi autenticada. A mensagem não muda o resultado de segurança. |
| Seleção do verificador | `.sig` presente é validado por OpenSSL 3; assinatura presente inválida ou malformada continua fatal. Se `.sig` estiver ausente ou não puder ser baixado, o patch tenta `.sshsig` quando `ssh-keygen -Y verify` está disponível. Se também faltar assinatura verificável ou backend, retorna sucesso após o aviso. | O fallback amplia o conjunto de condições em que a instalação prossegue sem autenticação. Isso inclui releases legadas sem `.sshsig` em hosts sem OpenSSL 3 e falhas no download da assinatura sem alternativa que autentique o manifest. |
| Gate de release | O `cross-compile.yml` da base exige que o draft servido inclua `SHA256SUMS.txt.sshsig` e valida o asset com o verificador do instalador. A #6829 não altera esse workflow. | O gate reduz a chance de uma nova release normal sair sem o asset, mas não cobre releases antigas já publicadas, instaladores públicos não atualizados nem a falha de download/ausência de backend no bootstrap. Release pós-merge não observada. |
| Comentário automático de revisão | O primeiro commit `e0bd5d2` havia removido duas asserções de teste que acompanhavam o `.sshsig` do workflow. O segundo commit `cb16e61` restaura os pinos de quatro assets no teste Gate B e o teste que confere o `.sshsig` servido e a recusa do draft sem esse asset. | A divergência apontada pela revisão automática foi corrigida no head atual. Não há base nesta revisão para tratar aquele alerta como falha ainda ativa. |
| Validação upstream | A descrição da PR afirma cobertura para assinaturas ausentes, válidas/inválidas, avisos por plataforma, mutação, ShellCheck e canários. | São resultados declarados pelo autor; não foram executados nem verificados aqui. O status final dos checks não foi confirmado. |

## Resultado e estado do Gate A00

**A #6829 melhora a comunicação, mas não corrige a falta de autenticação; sua política continua fail-open.** O diff identifica corretamente o limite, mas prossegue sem assinatura para permitir instalações em hosts/release sem um verificador utilizável. Em um shell installer não interativo, a presença de instrução explícita não equivale a uma aprovação consciente por instalação. Não há mudança no `main` até o head observado.

P149 permanece aberto. Para fechar, é necessária uma decisão explícita sobre compatibilidade de releases antigas e uma política que não aceite um manifest não autenticado sem gate humano/operacional, ou um verificador portátil; além disso, observar publicação e implantação reais. O gate atual de release que exige `.sshsig` é evidência favorável para releases futuras, mas não resolve artefatos legados nem endpoints do site/Windows. Sem nota, CVSS ou adoção. Matriz N/D e Gate A00 PENDENTE.

## Fontes

- [PR #6829](https://github.com/freenet/freenet-core/pull/6829)
- [Diff da PR #6829](https://github.com/freenet/freenet-core/pull/6829/files)
- [Commit `e0bd5d2` — alteração de aviso/fallback](https://github.com/freenet/freenet-core/commit/e0bd5d2)
- [Commit `cb16e61` — restaura os testes do gate SSHSIG](https://github.com/freenet/freenet-core/commit/cb16e61c67bfe32012e32ca230949d1b860135a9)
- [`cross-compile.yml` na base `825ee447`, validação do `.sshsig` servido](https://github.com/freenet/freenet-core/blob/825ee447e15542ae51708069682b24802a01a0cb/.github/workflows/cross-compile.yml#L985-L1009)
- [P149 — downgrade no bootstrap](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md) · [P188 — revisão inicial da #6829](A00-P188-FREENET-LOUD-UNVERIFIED-INSTALL-WARNING-REVIEW-2026-12-12.md) · [P192 — rechecagem de rollout](A00-P192-FREENET-SSHSIG-MERGE-ROLLOUT-RECHECK-2026-12-12.md)
