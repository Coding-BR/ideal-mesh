# A00 — admissão do estado E2EE no River

Adiciona P52, cruzando a validação River com o primeiro armazenamento Freenet. O merge em estado existente filtra corpos públicos não-evento em sala privada, mas o `validate_state` não aplica esse predicado e o Freenet pode gravar diretamente o estado completo no primeiro armazenamento. Registra também que o contrato aceita versões antigas do segredo e deixa a escolha da versão mais nova ao emissor. Lacuna estática condicionada; sem exploração reproduzida, build, testes ou adoção.
