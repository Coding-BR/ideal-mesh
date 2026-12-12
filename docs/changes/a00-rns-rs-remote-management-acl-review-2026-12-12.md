# A00 P147 — ACL de gestão remota e runtime config no rns-rs

- **Data:** 12/12/2026
- **Objetivo e escopo:** fechar a revisão de autorização aberta em P146; rastrear `/status`, `/path`, `/list` e as operações RPC de runtime config, comparando o commit `rns-rs` fixado com Reticulum Python 1.6.2.
- **Mudança:** registrado que o `rns-rs` só aplica `remote_management_allowed` quando a lista efetiva não está vazia; lista omitida/vazia permite `/status` e `/path` sem identidade identificada. Entradas inválidas são ignoradas e podem produzir o mesmo caso. O upstream `ALLOW_LIST` nega todos com lista vazia e rejeita entradas malformadas.
- **Efeito/riscos:** exposição condicional de estatísticas e tabelas de caminhos/taxas quando `enable_remote_management` está habilitado. O RPC pode alterar enforcement de stamps, mas o bind revisado é local/loopback, com HMAC; os endpoints de gestão remota não encaminham runtime-config. Sem execução remota ou alteração de política por peer de rede demonstrada.
- **Pins/evidência:** `rns-rs` `61d35c4da50a95753eef6a5a1cfb9cb51bd42813`; Reticulum 1.6.2 tag objeto `68605d43dcab8fabec3ef3f59a3723beba520a09`, commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`. A assinatura SSH do tag não foi validada por falta de `gpg.ssh.allowedSignersFile`.
- **Verificação:** leitura estática de configuração, startup, despacho ACL, handlers, RPC e código Python de referência. Nenhum build, teste, script, interop, tráfego ou reprodução executado; `git diff --check` no Ideal Mesh.
- **Critérios de aceite:** localizar a regra efetiva para lista vazia/inválida; separar controle local de gestão remota; registrar alcance e limites; manter notas N/D.
- **Decisão:** sem seleção, veto ou aprovação; matriz N/D e gate A00 PENDENTE. Recomendada correção futura de deny-by-default e testes negativos no candidato.
- **Arquitetura e snapshots:** sem mudança; ADRs e snapshots mantidos.
