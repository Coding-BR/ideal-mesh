# Registro P232 — disponibilidade dos pins de fonte upstream

- **Mudança:** criado o relatório P232 e CSV/JSON para verificar commits e caminhos dos 664 pins P225 contra repositórios públicos.
- **Resultado:** 661 commits encontrados; 320 caminhos de pacote em subárvore e 341 commits na raiz confirmados. Três SHAs de crates.io não foram recuperáveis via API/fetch no upstream público consultado.
- **Evidência de entrada:** 663 nós P225 expandidos para 664 pares commit/caminho; commits dos archives continuam ligados aos hashes P219/P231.
- **Limites:** disponibilidade não autentica publicador nem prova que o archive corresponde à árvore. Os três resultados negativos não provam inexistência histórica ou adulteração.
- **Verificação:** 330 repositórios GitHub consultados pela API; sete pins em Codeberg/GitLab conferidos por Git. Sem build, suíte de testes ou execução de candidatos.
- **Arquivos:** relatório P232, CSV e resumo JSON; atualização do índice A00, README, CHANGELOG e continuidade P225.
- **Estado:** nenhuma dependência, nota, seleção ou arquitetura mudou; Gate A00 permanece pendente.
