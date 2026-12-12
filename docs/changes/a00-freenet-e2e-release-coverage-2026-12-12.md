# Registro de alteração — A00 P154

- **Objetivo:** verificar se os instaladores Freenet publicados recebem a validação E2E pós-release prevista no processo.
- **Escopo:** documentação A00; workflow e `docs/RELEASING.md` fixados na tag `v0.2.177`; API pública de execuções.
- **Resultado:** o workflow só tem gatilhos manual e PR do próprio YAML. A documentação exige execução pré e pós-release, porém a API retorna dez runs, todas PR; a mais recente foi 08/12, antes das releases `v0.2.175`–`v0.2.177`. O workflow concede apenas `contents: read`, não referencia `secrets.*` e executa o instalador live em runner hospedado. A conclusão é falta de evidência de pós-release para as versões observadas, não falha de instalador.
- **Riscos e limites:** o endpoint live executado no E2E pode controlar o código e o resultado desse job; impacto limitado pelo token read-only e runner efêmero. Permissões privadas do GitHub e execução externa à API consultada não foram verificadas.
- **Interfaces/arquitetura:** nenhuma interface Ideal Mesh alterada; sem mudança de arquitetura ou snapshot.
- **Critérios de aceite:** fonte da tag atual, processo escrito, histórico de runs e limite de privilégios relacionados no registro.
- **Verificação executada:** leitura estática e consultas read-only à API/website GitHub. Nenhum workflow, teste, script ou instalador executado.
