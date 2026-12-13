# Registro de mudança — triagem dos artifacts esperados do P233

Data: 13/12/2026. Etapa: A00, comparação estática de archives Cargo.

P243 mostra que os cinco diagnósticos “Cargo não gerou artifact esperado” vieram após sucesso do comando e resultam de nome/versão/caminho checados pelo comparador: divergência de versão em `http` e `reqwest`, divergência de nome em `directories-next` e caminho de membro não informado para `rand_chacha` e `dirs-sys-next`. Os archives locais tiveram SHA-256 conferido com P219; não foram empacotados novamente nem promovidos a equivalentes.

Arquivos atualizados: relatório P243, relatório P233 e índices README, CHANGELOG, ETAPA-00 e MATRIZ. CSVs e hashes P219/P231/P233 preservados. Sem mudança de dependência, seleção, snapshot ou arquitetura. Nenhum teste, build, script ou código de candidato foi executado. Gate A00 permanece PENDENTE.
