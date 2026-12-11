# A00 — confidencialidade do estado de contratos Freenet

Adiciona P50 para resolver a política de leitura do estado Freenet. O whitepaper oficial define estado de contrato como público e legível por peers que consigam roteá-lo; delegates guardam estado privado local. O getter local sem ACL por origem é compatível com esse desenho, mas estado privado precisa de cifragem de conteúdo pela aplicação. O padrão de sincronização privada ainda não está implementado. Sem vulnerabilidade confirmada ou decisão de adoção; revisão estática, sem build/testes/runtime e sem mudança arquitetural.
