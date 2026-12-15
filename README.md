# ARA 667 · Pesquisa de Satisfação Automática

![Demonstração do ARA 667: o líquido do termômetro gigante subindo até 65/100](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 667: termômetro de satisfação com carinhas de detrator a promotor">

> **O termômetro gigante pergunta no momento certo da jornada — e nada é enviado de verdade.**

Pesquisa de satisfação **local e privada**, em Rust só com a
biblioteca padrão e **zero crates externas**. **Gatilhos por evento
da jornada** decidem quando perguntar (compra entregue, atendimento
encerrado, primeira semana de uso, renovação, cancelamento, visita
à loja), com **regras anti-cansaço** — cooldown entre pesquisas,
teto por cliente e nada de perguntar duas vezes pelo mesmo evento.
As respostas viram **NPS, CSAT, distribuição de notas e comentários
classificados por tema e sentimento**, tudo calculado nesta
máquina. O plano de disparo é uma **simulação local rotulada**:
nenhuma pesquisa sai daqui.

## O que ele faz

- **Gatilhos da jornada**: cada evento tem tipo de pesquisa
  (NPS 0–10 ou CSAT 1–5), atraso em dias e pergunta própria —
  CSAT um dia depois da entrega, NPS na primeira semana de uso e
  na renovação, CSAT logo após o atendimento, e assim por diante.
  Regras, `cooldown_dias` e `max_por_cliente` são configuráveis no
  próprio JSON da jornada.
- **Anti-cansaço com motivo**: cada evento vira uma pesquisa
  **agendada** no dia certo ou **suprimida** com a razão escrita
  (“cooldown de 30 dias”, “teto de 4 pesquisas por cliente”,
  “mesmo evento já pesquisado”). Cliente satisfeito não é cliente
  perseguido.
- **NPS de verdade**: promotores (9–10), neutros (7–8) e
  detratores (0–6), `NPS = % promotores − % detratores`.
- **CSAT de verdade**: % de notas 4–5, média e distribuição
  completa das notas dos dois tipos.
- **Temperatura do termômetro** (0–100): média do NPS reescalado
  com o CSAT — o número único que sobe no tubo de vidro.
- **Comentários classificados** por tema (entrega, atendimento,
  preço, produto, site/app, pagamento) e sentimento
  (positivo/neutro/negativo) por palavras-chave em português, sem
  acento e sem IA. **Segredos mascarados**: e-mail, telefone e
  `token=…` num comentário viram `••••`.
- **Validação honesta**: evento desconhecido, nota fora da escala
  (NPS 11, CSAT 0) e JSON quebrado dão erro descritivo, não número
  inventado.

## A demonstração (offline, valores reais)

Jornada e respostas fictícias fixas (referência 2026-12-15; os dias
são relativos a ela):

```console
$ ./bin/ara667 demo
ARA 667 · Pesquisa de Satisfação Automática — demonstração (offline)
O termômetro gigante pergunta no momento certo da jornada — e nada é enviado de verdade.
Data de referência: 2026-12-15 · cooldown de 30 dias · teto de 4 pesquisas por cliente

Plano de disparo (simulação local, nada enviado):
  dia -40 → disparo dia -39 · Marina   compra_entregue        agendado   [CSAT] Como foi sua experiência com a entrega? (1 a 5)
  dia -38 → disparo dia -38 · Marina   atendimento_encerrado  suprimido  (cooldown de 30 dias (última pesquisa no dia -39))
  dia -33 → disparo dia -33 · Marina   primeira_semana_uso    suprimido  (cooldown de 30 dias (última pesquisa no dia -39))
  dia  -5 → disparo dia  -5 · João     visita_loja            agendado   [CSAT] Como foi sua visita à loja hoje? (1 a 5)
  dia  -3 → disparo dia  -2 · Lúcia    cancelamento           agendado   [CSAT] Como foi o processo de cancelamento? (1 a 5)
  dia  -2 → disparo dia   0 · Marina   renovacao              agendado   [NPS] De 0 a 10, quanto você recomendaria a gente a um amigo?
  …
  9 eventos · 4 pesquisas agendadas · 5 suprimidas (anti-cansaço)

Resultados das respostas (fictícias):
  NPS 40 (5 respostas: 3 promotores, 1 neutros, 1 detratores)
  CSAT 60% (5 respostas, média 3.80, 3 satisfeitos com 4–5)
  Temperatura do termômetro: 65/100
  Comentários por tema:
    atendimento    3 comentário(s) · 2 positivo(s) · 1 negativo(s)
    entrega        2 comentário(s) · 1 positivo(s) · 1 negativo(s)
    produto        2 comentário(s) · 1 positivo(s) · 1 negativo(s)
    …
```

Repare na Marina: ela teve três eventos em uma semana e recebeu
**uma** pesquisa; a seguinte só na renovação, 39 dias depois. É
esse o “momento certo”.

![Print da interface: termômetro gigante com carinhas e prancheta com o placar](assets/print.png)

![Gráfico da demo: distribuição de notas NPS e CSAT com o termômetro](assets/grafico.svg)

O gráfico é gerado pelo próprio código (`./bin/ara667 grafico`),
byte a byte determinístico — `make check` e o CI conferem com `diff`.

## Como rodar

Requer Rust (cargo). Sem baixar crate nenhuma:

```console
./bin/ara667 demo                              # demonstração offline
./bin/ara667 planejar exemplo/jornada.json     # plano de disparo (simulação)
./bin/ara667 calcular exemplo/respostas.json   # NPS/CSAT/temas
./bin/ara667 demo --json                       # tudo em JSON
./bin/ara667 grafico                           # gera assets/grafico.svg
./bin/ara667 serve                             # termômetro em http://127.0.0.1:6670/
make test                                      # testes
make check                                     # testes + gráfico com diff + exemplos
```

Formatos (JSON local):

```json
{"eventos": [{"cliente": "Marina", "evento": "compra_entregue", "dia": -40}],
 "cooldown_dias": 30, "max_por_cliente": 4}
{"respostas": [{"cliente": "Marina", "tipo": "nps", "nota": 10,
                "comentario": "Adorei o produto"}]}
```

## A interface: termômetro gigante de satisfação

Em `http://127.0.0.1:6670/` fica o **termômetro de feira** em placa
de madeira: **tubo de vidro** com o líquido subindo até a
temperatura calculada, **bulbo** com a leitura, escala 0–100 com
**carinhas** do detrator ao promotor e placar NPS/CSAT/respostas.
Ao lado, a **prancheta da jornada** lista cada disparo agendado ou
suprimido (com o motivo) e os comentários por tema — e um campo
para colar suas respostas e ver o líquido se mexer.

## API JSON (só 127.0.0.1:6670)

| Rota | O que faz |
| --- | --- |
| `GET /api/health` | `{"ok":true,"agente":"ara667","porta":6670,…}` |
| `GET /api/demo` | plano de disparo + resultados da demo |
| `POST /api/planejar` | `{"eventos":[…]}` → disparos agendados/suprimidos (simulação) |
| `POST /api/calcular` | `{"respostas":[…]}` → NPS/CSAT/distribuição/temas/temperatura |

## Testes

11 testes de integração (`cargo test`), 100% offline: valores
conferidos da demo (NPS 40, CSAT 60%, temperatura 65), cooldown e
teto por cliente no plano, casos extremos de NPS/CSAT,
classificação de comentários, máscara de segredos, entradas
inválidas, configuração personalizada, JSON recursivo e
gráfico/página determinísticos.

## Privacidade

Tudo roda **nesta máquina**: servidor só em `127.0.0.1:6670`, sem
CDN, sem telemetria, sem conta — e **nenhuma pesquisa é enviada de
verdade**: o 667 planeja e calcula; quem dispara (se quiser) é
você, pelo seu canal, com o plano revisado. Segredos em comentários
são mascarados em qualquer saída.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
