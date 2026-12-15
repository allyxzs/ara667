# Changelog

## 1.0.0 — 2026-12-15

- Lançamento do ARA 667 Pesquisa de Satisfação Automática:
  pesquisas enviadas no momento certo da jornada, em Rust (só
  stdlib, zero crates externas), local e privado.
- Gatilhos por evento da jornada (compra entregue, atendimento
  encerrado, primeira semana de uso, renovação, cancelamento,
  visita à loja), cada um com tipo de pesquisa (NPS/CSAT), atraso
  em dias e pergunta própria; regras, cooldown e teto por cliente
  configuráveis no JSON da jornada.
- Anti-cansaço de verdade: cooldown entre pesquisas do mesmo
  cliente, teto de pesquisas por cliente e nada de perguntar duas
  vezes pelo mesmo evento — cada supressão vem com o motivo. O
  plano de disparo é simulação local rotulada: nada é enviado.
- Cálculo de resultados: NPS (promotores/neutros/detratores),
  CSAT (% de 4–5 e média), distribuição completa das notas,
  temperatura do termômetro (0–100) e comentários classificados
  por tema (entrega, atendimento, preço, produto, site/app,
  pagamento) e sentimento, com segredos mascarados.
- Interface-objeto: termômetro gigante de feira em placa de
  madeira — tubo de vidro com líquido até a temperatura calculada,
  bulbo com a leitura, escala com carinhas de detrator a promotor,
  placar NPS/CSAT e prancheta da jornada com disparos e temas.
  Servidor só em `127.0.0.1:6670`, com API JSON (`/api/health`,
  `/api/demo`, `POST /api/planejar`, `POST /api/calcular`).
- CLI com `demo` determinística offline, `planejar`, `calcular`,
  `grafico`, `serve`, `--version` e `--help`.
