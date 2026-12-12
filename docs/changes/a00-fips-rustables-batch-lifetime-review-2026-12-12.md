# Registro de mudança — A00-P112

- **Data:** 12/12/2026
- **Arquivos:** relatório P112 e índices/estado das fichas A00.
- **Mudança:** registra a obrigação não fechada de lifetime/aliasing entre `Batch::writer` e seu `Box<Vec<u8>>`, além de separar a chamada de cleanup do caminho próprio de rebuild.
- **Por quê:** P110 deixou o cleanup via `rustables` fora do recorte; confirmar alcance e ciclo de vida no pacote fixado.
- **Riscos/interfaces:** lifetime mutável estendido a `'static`, movimentação/liberação do buffer, socket Netlink e parser. Sem confirmação dinâmica de UB, sem injeção local avaliada e sem achado remoto demonstrado.
- **Verificação:** leitura estática de FIPS SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, `rustables 0.8.8`/checksum do lockfile e fonte VCS fixada. Sem build, teste, Miri, sanitizer, fuzzing ou syscall.
- **Critérios de aceite:** documentar owner/reference, ordem de encerramento, caminhos de cleanup e rebuild; distinguir obrigação de soundness não validada do achado P57 de alinhamento.
- **Decisão:** solicitar revisão humana do invariante; nenhuma fonte upstream, dependência, arquitetura ou snapshot foi alterado.
