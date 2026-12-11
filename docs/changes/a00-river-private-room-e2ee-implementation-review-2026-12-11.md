# A00 — E2EE de salas privadas no River

Adiciona P51, revisão estática do commit `0086047c94cf6fa01375478508bb668761fd9660` do River. O cliente cifra corpos privados com AES-256-GCM antes de entregá-los ao outbox; segredos de sala são distribuídos por wraps híbridos X25519 + ML-KEM-1024 e blobs AES-GCM assinados pelo proprietário. A análise também registra metadados visíveis, forward secrecy menos granular que ratchets por mensagem e questões pendentes de custódia local. Sem adoção, mudança arquitetural, build ou testes; gate A00 continua pendente.
