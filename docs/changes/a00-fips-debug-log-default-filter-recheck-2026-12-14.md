# Registro de mudança — filtro DEBUG default do FIPS (P275)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** verificar se logs DEBUG de recusa/abandono do rekey aparecem no default e se podem ser habilitados seletivamente.
- **Escopo/interfaces:** revisão estática de `node.log_level`, inicialização de tracing e documentação da CLI no FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`.
- **Resultado:** nível default é INFO, então os eventos DEBUG de P273/P274 não aparecem sem override. `RUST_LOG` substitui o filtro e aceita nível global mais target específico; `RUST_LOG=debug` também pode liberar DEBUG do `nostr_sdk`, enquanto o log de recusa inclui endereço e pode repetir por pacote.
- **Arquivos:** relatório P275; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** fonte e documentação consultadas; pin revalidado. Nenhum teste, build, benchmark ou daemon foi executado. `git diff --check` passou para higiene documental.
- **Limites:** filtros e retenção de deployment não foram examinados. Sem mudança de arquitetura, ADR, snapshot ou seleção; Gate A00 PENDENTE.
