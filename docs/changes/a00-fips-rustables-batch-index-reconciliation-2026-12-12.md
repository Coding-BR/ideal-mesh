# A00 — reconciliação dos índices de `rustables::Batch`

- **Data:** 12/12/2026
- **Objetivo e escopo:** confirmar que P148 se aplica ao artefato `rustables` realmente resolvido pelo FIPS v0.5.3 e fazer os resumos do A00 refletirem a classificação já registrada. Sem nova revisão de soundness nem mudança de escopo técnico.
- **Verificação do pin:** `Cargo.lock` do FIPS fixa `rustables 0.8.8`, checksum SHA-256 `9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d`; o arquivo `.crate` local tem o mesmo SHA-256. O `.cargo_vcs_info.json` extraído do pacote associa o código ao commit `81e36090615defa5832847dcc54c63c008bc5c2e`. A fonte examinada mantém a ordem `buf`/`writer`, o lifetime forjado em `Batch::new` e os caminhos públicos `finalize`/`send` descritos por P148.
- **Alcance no candidato:** o FIPS usa `Batch::send` no cleanup NAT e `Batch::finalize` no rebuild. Os testes-fonte de `rustables` consultados exercitam a serialização de batches; não foi encontrado caso de teste específico para descarte sem finalização. Nenhum teste foi executado.
- **Documentação reconciliada:** `README.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/FICHA-FIPS.md`, `docs/audit/MATRIZ.md`, `docs/audit/ETAPA-00.md` e a entrada P148 de `CHANGELOG.md` agora identificam `0.8.8` como versão afetada pelo achado P148 e preservam a distinção entre indicação estática e UB reproduzida.
- **Resultado e limites:** a aplicabilidade ao pin exato fica confirmada por lockfile, digest e metadata VCS. A classificação permanece “defeito estático de soundness fortemente indicado”; nenhuma UB em runtime, crash ou exploração foi reproduzida ou alegada. Não houve build, teste, Miri, sanitizer, syscall ou tráfego Netlink.
- **Decisão:** sem seleção, integração, mudança de nota ou alteração de dependência. Revisão/correção upstream e revisão humana seguem necessárias; Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança; ADRs, requisitos e snapshots permanecem inalterados.
- **Critérios de aceite:** o resumo do inventário, da ficha e da matriz aponta para o relatório P148 e não apresenta o achado como exclusivo de `0.9.0`; limites dinâmicos continuam explícitos.
