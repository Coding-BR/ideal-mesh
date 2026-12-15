# A00 P468 — rollback de `snow` no handshake rust-libp2p

**Leitura estática do pin P292.** A correspondência P467 permanece aberta para validação em execução e revisão especializada.

## Proveniência

- rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. Os arquivos de handshake e `Cargo.lock` conferem com o checkout desse commit.
- O lock e o SBOM P218 selecionam `snow 0.10.0`. O SHA-256 do archive é `599b506ccc4aff8cf7844bc42cf783009a434c1e26c964432560fb6d6ad02d82`. Conferimos os bytes de `handshakestate.rs`, `symmetricstate.rs` e `cipherstate.rs` extraídos contra o archive.
- [RUSTSEC-2026-0626](https://rustsec.org/advisories/RUSTSEC-2026-0626.html) descreve rollback incompleto do estado de cifra após erro de handshake. Indica correção em `0.10.2` na série 0.10. O [patch upstream](https://github.com/mcginty/snow/commit/1727bba89f9b576d17db102811ad50da51ef6af2) inclui restauração de estado e testes de regressão.

## Caminho observado

1. O [manifesto de noise](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/Cargo.toml#L27-L31) declara `snow = "0.10"`. O pin usa o padrão Noise XX.
2. Em `snow 0.10.0`, `read_message` e `write_message` restauram o checkpoint em erro. O checkpoint contém os dados simétricos internos, enquanto o objeto de cifra fica separado. A mistura de chave altera esse objeto. Esse arranjo é compatível com a condição descrita no advisory.
3. O [codec](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/io/framed.rs#L101-L135) converte erros de leitura e escrita em erro de I/O. O [handshake](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/io/handshake.rs#L190-L245) propaga esses erros.
4. Os upgrades [inbound e outbound](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/noise/src/lib.rs#L184-L224) criam um estado por conexão e usam `?` nas etapas. Nesses caminhos, uma falha encerra o future e descarta o estado local. Não encontramos repetição da etapa de cifra após erro nesses dois fluxos.

## Interpretação e próxima verificação

O advisory descreve impacto de confidencialidade condicionado à repetição de criptografia. O fluxo local examinado não demonstra essa condição. O encerramento da conexão após erro ainda precisa ser confirmado em execução. A análise não cobre todos os consumidores de `snow`, limites globais de recursos ou comportamento do transporte externo.

Após aceite P35 e autorização, testar os dois sentidos do upgrade com entrada inválida, verificar término da conexão e confirmar que uma conexão nova consegue completar o handshake. Avaliar `snow >= 0.10.2` em uma cópia descartável, incluindo compatibilidade, lock e testes negativos. Qualquer atualização exige revisão antes de modificar o pin P292. Nenhum teste de candidato foi executado, e não há nota ou seleção aprovada.
