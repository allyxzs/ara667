# ARA 667 — Pesquisa de Satisfação Automática
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara667 demo

serve: build
	./bin/ara667 serve

grafico: build
	./bin/ara667 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara667 grafico /tmp/ara667-grafico-check.svg
	diff assets/grafico.svg /tmp/ara667-grafico-check.svg
	./bin/ara667 planejar exemplo/jornada.json > /dev/null
	./bin/ara667 calcular exemplo/respostas.json > /dev/null

clean:
	cargo clean
