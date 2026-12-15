# Registro de mudança — reentrada L e reutilização do índice FIPS (P391)

- **Data:** 14/12/2026.
- **Objetivo:** tornar observável o replay do pacote salvo L após o drain e verificar se o teste distingue a remoção da sessão antiga da reutilização numérica do índice.
- **Escopo:** leitura estática do FIPS v0.5.3 no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, incluindo `ReceivedPacket`, `handle_encrypted_frame`, allocator e fixture `stored_msg2`.
- **Resultado:** o harness pode clonar e reapresentar um pacote diretamente ao handler. O lookup por receiver index descarta índice ausente antes da decriptação. O responder, porém, libera `p0` e aloca a pending em seguida usando índices aleatórios; se o número coincidir, a asserção atual que trata qualquer mapeamento como vazamento confunde pending nova com sessão drenada. P391 define ramos de teste para ambas as situações.
- **Limites:** análise estática; nenhum teste/build/tráfego executado e nenhuma colisão reproduzida. Sem alteração de código candidato ou snapshot. Gate A00 e P35 pendentes.
- **Verificação:** checkout local do source pinado; leitura do handler, allocator e fixture de adoção/expiração.
