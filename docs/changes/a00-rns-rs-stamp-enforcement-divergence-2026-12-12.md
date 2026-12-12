# A00 P146 — divergência de enforcement de stamps no rns-rs

- **Data:** 12/12/2026
- **Objetivo e escopo:** comparar a opção `[stamps] enforce_stamps` do `rns-rs` com o Reticulum Python 1.6.2 em código fixado; revisão estática de parse, aplicação e gates de recepção.
- **Mudança:** registrado que `enforce_stamps = no` no rns-rs desliga as verificações de stamps de anúncio/pedido de rota e pedido de link; no upstream, a configuração só pode ligá-las. Defaults de ambos continuam ligados.
- **Efeito/riscos:** divergência intencional para compatibilidade com peers antigos; reduz a barreira de prova de trabalho contra abuso de recursos no nó configurado para aceitá-los. Sem bypass de autenticação/cripto demonstrado. A autorização dos runtime keys permanece por revisar.
- **Pins/evidência:** rns-rs `61d35c4da50a95753eef6a5a1cfb9cb51bd42813`; tag Reticulum 1.6.2 objeto `68605d43dcab8fabec3ef3f59a3723beba520a09`, apontando a `88bbf939a8e2a3b61f2504d011cfd685c9de290c`. `git ls-remote` e checkout confirmam os refs. `git verify-tag` não pôde validar a assinatura SSH por falta de `gpg.ssh.allowedSignersFile`.
- **Verificação:** leitura estática dos parsers, configurações, gates e teste-fonte; nenhum build, teste, script ou interop foi executado. `git diff --check` no Ideal Mesh.
- **Critérios de aceite:** registrar comportamento de ambos os lados, consequência limitada ao gate de proof-of-work, motivo declarado, estado de assinatura e lacunas de runtime; preservar notas N/D.
- **Decisão:** sem seleção, veto ou aprovação; gate A00 continua pendente. FIPS/Freenet mantêm prioridade normativa.
- **Arquitetura e snapshots:** sem alteração de arquitetura, ADR, dependência ou snapshot.
