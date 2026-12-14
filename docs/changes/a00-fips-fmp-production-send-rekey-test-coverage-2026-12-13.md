# A00 P251 — caminho de envio FMP durante rekey

- **Data:** 13/12/2026
- **Objetivo e escopo:** confirmar no FIPS `master` SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa` se o caminho de produção impede envio na sessão atual durante rekey pendente e reexaminar a cobertura-fonte do alias ARM32.
- **Mudanças:** novo relatório P251; referências por linha do P250 alinhadas às linhas reais do blob fixado; índices e resumos A00 atualizados.
- **Conclusão:** os caminhos Unix/UDP com worker e inline chamam `ActivePeer::seal` e chegam ao `Rekey::seal`; não há gate por estado de rekey no `send_frame`. Forward de datagramas usa o mesmo envio FMP. Os testes-fonte atuais não têm vetor para `diff = 2^32 + 1`; o workflow Android armv7 faz Clippy da biblioteca e não executa esses testes no alvo.
- **Verificação:** checkout upstream somente para leitura no SHA conferido; inspeção de `send_frame`, `ActivePeer::seal`, `Rekey::seal`, encaminhamento, testes-fonte e workflow; `git diff --check`. Nenhum código upstream foi executado, e nenhum build, teste ou tráfego foi realizado.
- **Riscos/limites restantes:** não foi demonstrada duração de sessão sem cutover, exploração por rede ou efeito downstream em runtime. A cadência real de rekey e o vetor ARM32 continuam sem medição.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, snapshots e requisitos normativos permanecem inalterados.
