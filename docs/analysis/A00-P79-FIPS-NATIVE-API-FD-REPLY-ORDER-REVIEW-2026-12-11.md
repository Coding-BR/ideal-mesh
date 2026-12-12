# A00 P79 — ordem de replies e descritores da API nativa FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Revisar a sincronização entre comandos e replies que carregam descritores via `SCM_RIGHTS`, especialmente a cópia que o servidor mantém para evitar coleta prematura no macOS. Análise estática do FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. **Interfaces afetadas:** `Connection::run`, `fdpass::reply` e o `Wire` da biblioteca cliente. Critérios: seguir o descriptor da resposta até o próximo comando, verificar se o protocolo impede pipeline e delimitar o comportamento dos clientes suportados. Sem build, testes ou runtime.

Referências: [ciclo server-side do descritor mantido entre replies](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L1332-L1357), [reply e descriptor enviados juntos por `sendmsg`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/fdpass.rs#L52-L82), [cliente biblioteca envia um comando e lê sua reply antes de retornar](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/client/mod.rs#L206-L243), [API descreve a cópia mantida até o próximo comando/EOF](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L17-L24), [probe de socket em voo e teste Darwin previsto](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/dgram_probe.rs#L481-L550).

## Evidências

- Cada reply e seu `SCM_RIGHTS` são enviados juntos em um `sendmsg`. O servidor guarda `OwnedFd` em `kept` depois do envio para que a mensagem não seja a única referência ao flow/listener ainda não recebido.
- Ao completar a leitura do próximo comando, `Connection::run` descarta `kept` antes de responder ao novo comando. Não há confirmação explícita de que a reply anterior foi recebida; o servidor assume que o próximo comando prova isso, mas a própria documentação do código ressalva o caso de pipeline.
- O caminho da biblioteca cliente faz `send` e depois lê a próxima reply em `Wire::call`; as operações abrem um `Wire` para o setup e o descartam após receber o descriptor. Esse cliente não cria pipeline.
- A API também aceita conexões que enviam múltiplas linhas JSON sequenciais. A implementação não rejeita uma segunda linha já enviada antes da primeira reply ser recebida.
- A documentação do FIPS e o probe `dgram_probe` registram que, em Darwin, o collector de descriptors pode fechar um socket cujo único owner restante esteja em uma mensagem `SCM_RIGHTS` ainda não lida. O arquivo contém um teste condicional ao macOS para observar isso; ele não foi executado nesta revisão.

## Resultado e limites

Há uma precondição de ordenação que o servidor não impõe ao protocolo: em um cliente raw que pipeline a segunda linha antes de receber a primeira reply, o daemon pode liberar sua última cópia do descriptor enquanto a mensagem anterior ainda está pendente. No macOS, isso pode permitir ao collector encerrar o flow/listener entregue e fazer a primeira operação parecer fechada. O caminho da biblioteca cliente suportada serializa a troca e não apresenta essa condição; não afirmo impacto para esse caminho.

O risco é condicional a API habilitada, acesso local ao socket, cliente customizado/raw e uso no macOS; não é remoto. A mitigação documental mínima é declarar “uma chamada pendente por conexão”; para uma garantia independente do cliente, o protocolo precisaria de confirmação explícita ou outro esquema de lifecycle. Sem execução do probe e sem exploração, a consequência permanece uma inferência apoiada no contrato descrito pelo código upstream. A00 permanece pendente.
