# A00 — armazenamento e ciclo de vida da chave FIPS

Adiciona P53 à ficha do FIPS. Rastreia a chave nsec em YAML/arquivo e memória: gravação em Unix usa `0600` e `O_NOFOLLOW`; o serviço Windows restringe a pasta padrão por ACL; a leitura de arquivo existente pode seguir symlink e apenas avisa sobre permissões Unix abertas; e o upstream documenta cópias residuais de segredo em memória. Persistência que falha pode resultar em identidade efêmera com aviso explícito. Revisão estática, sem build, teste, experimento de ACL, vulnerabilidade confirmada, nota ou adoção. Sem mudança de arquitetura.
