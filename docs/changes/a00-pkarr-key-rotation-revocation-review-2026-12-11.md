# A00 — registro documental: rotação e revogação PKARR

Data: 11/12/2026

## Escopo

P22 analisa atualização, TTL e migração de identidade PKARR no release `v9.0.0`, commit `345230027f17b94a322df385d8ce7b3dac294de3`.

## Evidência registrada

- A chave pública define o TLD e a chave do item mutável na DHT; uma chave nova cria outro identificador.
- Atualizações para a mesma chave são ordenadas por timestamp/sequence crescente; o cliente delega ao aplicativo a coordenação de publicações concorrentes.
- TTL é política local de frescor baseada em `last_seen`, não mecanismo de revogação. BEP 44 permite que terceiros reanunciem o mesmo item assinado sem a chave privada.
- Endpoint HTTPS pode encadear para outra chave PKARR, mas isso não transfere o TLD antigo nem define revogação/recuperação interoperável.
- Sem build, teste, benchmark, tráfego de DHT/relay, nota, adoção ou mudança de código/arquitetura. Matriz segue N/D.

## Impacto e reversão

Somente documentação e índices A00. Ideal Mesh ainda precisará definir âncora de confiança, migração, revogação e expiração de forma própria. Reverter este registro remove apenas evidência documental.
