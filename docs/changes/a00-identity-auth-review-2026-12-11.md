# A00 — registro de mudança documental: identidade e autenticação

Data: 11/12/2026

## Objetivo e escopo

Cruzar a revisão estática de identidade e autenticação de Iroh v1.6.0 e Veilid v0.5.8 com os requisitos normativos já existentes no Ideal Mesh.

## Evidência registrada

- P11 registra identidade, persistência de chaves e um caminho de erro Veilid que formata uma chave secreta.
- P12 rastreia assinaturas de `NodeInfo` e envelope, vínculo de peer info com o remetente RPC e a exceção provisória de bootstrap.
- P13 mapeia esses fatos contra `SECURITY.md`, SPEC v0.8/v0.9 e o histórico normativo v0.7; distingue evidência parcial de requisitos ainda N/D.

## Impacto

Somente documentação: P13 e índices de auditoria. Nenhuma regra normativa, snapshot, dependência, código de rede ou API foi alterada. A matriz permanece N/D e o gate A00 permanece pendente.

## Verificações

Leitura estática de arquivos nos commits fixados em P10. `git diff --cached --check` passou (verificação de whitespace). Build, testes, benchmarks, testes negativos e rede: não executados nesta mudança.

## Risco e reversão

O achado de formatação da chave secreta Veilid não foi alterado no upstream nem no Ideal Mesh. A reversão documental consiste em reverter este commit, sem impacto arquitetural.
